//! Application state and lifecycle (`iced::daemon`).
//!
//! `update` returns [`Effect`]s instead of iced tasks so lifecycle decisions are
//! unit-testable; [`App::perform`] turns them into tasks.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use iced::{Element, Size, Subscription, Task, Theme, window};
use lurky_core::dirs::APP_ID;
use lurky_core::os::Os;
use lurky_core::settings::{Settings, SettingsStore, ThemePreference};
use lurky_core::worker::{self, AppState, Command};
use lurky_platform::notify::{self, Notice};
use lurky_platform::single_instance::InstanceHandle;
use lurky_platform::tray::{
    Recorder, Status, StatusChange, Tray, TrayEvent, TrayMenu, Unavailable,
};
use lurky_platform::update::{AfterQuit, InstallKind, Installed};
use tokio::sync::mpsc::UnboundedSender;

use crate::tray::MenuAction;
use crate::{status, theme, tray, ui};

mod focus;
mod update;

pub use update::{Checked, Update, Updates};

/// How long Quit waits for the core worker before exiting anyway.
pub const QUIT_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone)]
pub enum Message {
    Core(worker::Event),
    /// Show and focus the main window (second launch, tray).
    Activate,
    /// macOS: the Dock icon was clicked.
    Reopen,
    /// macOS: Quit from the app menu, Dock or logout; needs a terminate reply.
    TerminateRequested,
    WindowOpened(WindowKind, window::Id),
    CloseRequested(window::Id),
    /// Close this kind of window if it is open, never quitting (About's
    /// Close button, single-instance `close-window` request).
    CloseWindow(WindowKind),
    WindowClosed(window::Id),
    WindowFocused(window::Id),
    WindowUnfocused(window::Id),
    /// Windows: the window's DPI changed.
    WindowRescaled(window::Id),
    OsThemeDetected(Theme),
    ThemeChanged(ThemePreference),
    Quit,
    QuitTimedOut,
    /// Open or focus a window (About button, tests).
    ShowWindow(WindowKind),
    StartAtLoginToggled(bool),
    StartAtLoginApplied(Result<(), String>),
    MenuBarOnlyToggled(bool),
    /// "Check for Updates…" in the macOS app menu and the main window.
    CheckForUpdates,
    /// An automatic check may be due.
    UpdateTick,
    UpdateChecked(Box<Result<Checked, String>>),
    /// A button of the update window.
    Update(ui::update::Msg),
    /// Percent of the download.
    UpdateProgress(u8),
    UpdateDownloaded(Result<PathBuf, String>),
    UpdateInstalled(Result<Installed, String>),
    AutoUpdateCheckToggled(bool),
    /// Create the tray icon; sent once, right after boot (the event loop runs).
    CreateTray,
    Tray(TrayEvent),
}

/// Side effects requested by [`App::update`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Effect {
    OpenWindow(WindowKind),
    FocusWindow(window::Id),
    CloseWindow(window::Id),
    /// Windows: give the window the exe's icon at its current DPI (once open, and
    /// when its DPI changes).
    SetWindowIcon(window::Id),
    DetectTheme,
    /// Background launch: give focus back to the previously active app.
    ReturnFocus,
    StartQuitTimer,
    /// End the process (event loop exit).
    Exit,
    /// macOS: allow the pending `applicationShouldTerminate:`.
    ReplyTerminate,
    ApplyStartAtLogin(bool),
    Notify(Notice),
    OpenUrl(String),
    CheckForUpdates,
    DownloadUpdate(Update),
    /// Install the downloaded file.
    InstallUpdate(InstallKind, PathBuf),
    /// Start the installer or the new version; the process ends next.
    StartAfterQuit(AfterQuit),
    /// Deliver [`Message::CreateTray`] once the event loop runs.
    CreateTray,
    /// macOS: show or hide the Dock icon; `activate` brings the app to front.
    SetDockIcon {
        visible: bool,
        activate: bool,
    },
}

/// The app's windows, at most one of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WindowKind {
    Main,
    About,
    /// App updates.
    Update,
}

impl WindowKind {
    /// Every kind, in declaration order (`kind as usize` indexes [`Windows`]).
    const ALL: [Self; 3] = [Self::Main, Self::About, Self::Update];

    fn title(self) -> &'static str {
        match self {
            Self::Main => ui::APP_NAME,
            Self::About => ui::about::TITLE,
            Self::Update => ui::update::TITLE,
        }
    }

    fn settings(self) -> window::Settings {
        let (size, min_size, resizable) = match self {
            Self::Main => (Size::new(480.0, 360.0), Some(Size::new(360.0, 280.0)), true),
            Self::About => (Size::new(360.0, 440.0), None, false),
            Self::Update => (ui::update::SIZE, None, false),
        };
        window::Settings {
            size,
            min_size,
            resizable,
            exit_on_close_request: false,
            // Wayland app_id / X11 WM_CLASS: links the window to `<APP_ID>.desktop`
            // (icon and name in the dock and window switcher).
            #[cfg(target_os = "linux")]
            platform_specific: window::settings::PlatformSpecific {
                application_id: lurky_core::dirs::APP_ID.to_owned(),
                ..Default::default()
            },
            // Windows: the small icon from creation on; `set_window_icon` adds the big one
            // once the window is open.
            #[cfg(windows)]
            icon: creation_icon(),
            ..window::Settings::default()
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum WindowState {
    #[default]
    Closed,
    Opening,
    Open(window::Id),
}

/// Each kind's state, indexed by `WindowKind as usize`.
#[derive(Debug, Clone, Copy, Default)]
struct Windows([WindowState; WindowKind::ALL.len()]);

impl Windows {
    fn get(&self, kind: WindowKind) -> WindowState {
        self.0[kind as usize]
    }

    fn set(&mut self, kind: WindowKind, state: WindowState) {
        self.0[kind as usize] = state;
    }

    fn kind_of(&self, id: window::Id) -> Option<WindowKind> {
        WindowKind::ALL
            .into_iter()
            .find(|&kind| self.get(kind) == WindowState::Open(id))
    }

    fn any(&self) -> bool {
        self.0.iter().any(|&state| state != WindowState::Closed)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lifecycle {
    Running,
    Quitting,
    Done,
}

/// Launch-time behavior switches.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Options {
    /// Register/unregister the OS login item (off for isolated profiles).
    pub manage_login_items: bool,
    /// Open windows without taking focus.
    pub background: bool,
}

/// Creates the tray icon; called on the main thread after boot.
pub type TrayFactory = Box<dyn FnOnce() -> Result<Box<dyn Tray>, Unavailable>>;

enum TrayState {
    /// Not created yet (before the first post-boot message).
    Pending(TrayFactory),
    Present(Box<dyn Tray>),
    Absent(Unavailable),
    /// Dropped at quit, which removes the icon.
    Removed,
}

/// Everything [`App::new`] needs from the outside world.
pub struct Deps {
    pub store: SettingsStore,
    pub settings: Settings,
    pub options: Options,
    /// Released on Quit so a relaunch during shutdown starts a fresh instance.
    pub instance: Option<InstanceHandle>,
    pub tray: TrayFactory,
    /// Whose platform rules to follow (tests pick one).
    pub os: Os,
    /// `None`: this app does not update itself.
    pub updates: Option<Arc<dyn Updates>>,
}

impl Deps {
    /// Default settings and options and a recording tray (tests).
    pub fn new(store: SettingsStore) -> Self {
        Self {
            store,
            settings: Settings::default(),
            options: Options::default(),
            instance: None,
            tray: Box::new(|| Ok(Box::new(Recorder::default()))),
            os: Os::current(),
            updates: None,
        }
    }
}

pub struct App {
    windows: Windows,
    lifecycle: Lifecycle,
    /// macOS asked to terminate and waits for our reply.
    terminate_pending: bool,
    core: Option<UnboundedSender<Command>>,
    core_state: AppState,
    store: SettingsStore,
    settings: Settings,
    /// Settings changed before the core worker was ready.
    unsaved: bool,
    start_at_login_error: Option<String>,
    save_error: Option<String>,
    /// Detected OS theme; `None` until detected.
    os_theme: Option<Theme>,
    options: Options,
    instance: Option<InstanceHandle>,
    tray: TrayState,
    /// The menu and status last given to the tray.
    tray_menu: Option<TrayMenu>,
    tray_status: Option<Status>,
    /// macOS: Dock icon state last applied; `None` before the first change.
    dock_icon: Option<bool>,
    origins: focus::Origins,
    os: Os,
    update: update::State,
}

impl App {
    pub fn new(deps: Deps) -> Self {
        Self {
            windows: Windows::default(),
            lifecycle: Lifecycle::Running,
            terminate_pending: false,
            core: None,
            core_state: AppState::default(),
            store: deps.store,
            settings: deps.settings,
            unsaved: false,
            start_at_login_error: None,
            save_error: None,
            os_theme: None,
            options: deps.options,
            instance: deps.instance,
            tray: TrayState::Pending(deps.tray),
            tray_menu: None,
            tray_status: None,
            dock_icon: None,
            origins: focus::Origins::default(),
            os: deps.os,
            update: update::State::new(deps.updates),
        }
    }

    /// Initial state plus the effects of launching: create the tray, open the
    /// main window (on macOS in menu-bar-only mode, only if there is no tray)
    /// and reconcile the login item with the settings.
    pub fn boot(deps: Deps) -> (Self, Vec<Effect>) {
        let mut app = Self::new(deps);
        let mut effects = vec![Effect::CreateTray];
        if !app.menu_bar_only() {
            effects.extend(app.show(WindowKind::Main));
        }
        if app.options.manage_login_items {
            effects.push(Effect::ApplyStartAtLogin(app.settings.start_at_login));
        }
        (app, effects)
    }

    pub fn window(&self, kind: WindowKind) -> WindowState {
        self.windows.get(kind)
    }

    pub fn core_state(&self) -> &AppState {
        &self.core_state
    }

    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// macOS "Menu bar only" is in effect.
    fn menu_bar_only(&self) -> bool {
        self.os == Os::MacOs && self.settings.menu_bar_only
    }

    /// `None` lets iced follow the system theme.
    pub fn theme(&self) -> Option<Theme> {
        theme::resolve(self.settings.theme, self.os_theme.clone())
    }

    /// With the `system` setting, the OS theme is re-read when a window opens
    /// or gains focus; no polling while no window is open.
    fn detect_theme(&self) -> Vec<Effect> {
        if self.settings.theme == ThemePreference::System {
            vec![Effect::DetectTheme]
        } else {
            vec![]
        }
    }

    pub fn update(&mut self, message: Message) -> Vec<Effect> {
        tracing::debug!(?message, "update");
        let effects = self.handle(message);
        // The Dock icon goes first, so a window opened next can take focus.
        let mut all = self.dock_icon_effects();
        all.extend(effects);
        all
    }

    fn handle(&mut self, message: Message) -> Vec<Effect> {
        match message {
            Message::Core(event) => self.on_core_event(event),
            Message::Activate | Message::Reopen => self.show(WindowKind::Main),
            Message::TerminateRequested => {
                self.terminate_pending = true;
                if self.lifecycle == Lifecycle::Done {
                    vec![Effect::ReplyTerminate]
                } else {
                    self.quit_by_user()
                }
            }
            Message::WindowOpened(_, id) if self.lifecycle != Lifecycle::Running => {
                vec![Effect::CloseWindow(id)]
            }
            Message::WindowOpened(kind, id) => {
                self.windows.set(kind, WindowState::Open(id));
                let mut effects = vec![Effect::SetWindowIcon(id)];
                effects.extend(self.detect_theme());
                // macOS does not activate the app for a new window: opened from
                // the tray it would sit behind the active app.
                effects.push(if self.options.background {
                    Effect::ReturnFocus
                } else {
                    Effect::FocusWindow(id)
                });
                effects
            }
            Message::CloseRequested(id) => self.close_window(id),
            Message::CloseWindow(kind) => self.close_kind(kind),
            Message::WindowClosed(id) => self.forget_window(id, true),
            Message::WindowFocused(id) => {
                self.origins.focused(id);
                self.detect_theme()
            }
            Message::WindowUnfocused(id) => {
                self.origins.unfocused(id);
                vec![]
            }
            Message::WindowRescaled(id) => vec![Effect::SetWindowIcon(id)],
            Message::OsThemeDetected(theme) => {
                self.os_theme = Some(theme);
                vec![]
            }
            Message::ThemeChanged(preference) => {
                self.settings.theme = preference;
                self.save_settings();
                self.detect_theme()
            }
            Message::Quit => self.quit_by_user(),
            Message::QuitTimedOut => {
                if self.lifecycle == Lifecycle::Quitting {
                    tracing::warn!("core worker did not stop in time; exiting anyway");
                }
                self.finish_quit()
            }
            Message::ShowWindow(kind) => self.show(kind),
            Message::StartAtLoginToggled(enabled) => {
                self.settings.start_at_login = enabled;
                self.start_at_login_error = None;
                self.save_settings();
                if self.options.manage_login_items {
                    vec![Effect::ApplyStartAtLogin(enabled)]
                } else {
                    vec![]
                }
            }
            Message::StartAtLoginApplied(result) => {
                if let Err(e) = &result {
                    tracing::error!(error = %e, "updating login item failed");
                }
                self.start_at_login_error = result.err();
                vec![]
            }
            Message::MenuBarOnlyToggled(on) => {
                self.settings.menu_bar_only = on;
                self.save_settings();
                vec![]
            }
            Message::CheckForUpdates => self.check_for_updates(),
            Message::UpdateTick => self.on_update_tick(),
            Message::UpdateChecked(checked) => self.on_update_checked(*checked),
            Message::Update(msg) => self.on_update(msg),
            Message::UpdateProgress(percent) => {
                self.on_update_progress(percent);
                vec![]
            }
            Message::UpdateDownloaded(file) => self.on_update_downloaded(file),
            Message::UpdateInstalled(installed) => self.on_update_installed(installed),
            Message::AutoUpdateCheckToggled(on) => {
                self.settings.auto_update_check = on;
                self.save_settings();
                vec![]
            }
            Message::CreateTray => self.create_tray(),
            Message::Tray(event) => self.on_tray(&event),
        }
    }

    fn on_core_event(&mut self, event: worker::Event) -> Vec<Effect> {
        match event {
            worker::Event::Ready(tx) => {
                self.core = Some(tx);
                if self.unsaved {
                    self.save_settings();
                }
                if self.lifecycle == Lifecycle::Quitting {
                    return self.stop_core();
                }
                vec![]
            }
            worker::Event::State(state) => {
                self.core_state = state;
                vec![]
            }
            worker::Event::SaveFailed(error) => {
                self.save_error = Some(error);
                self.refresh_tray();
                vec![]
            }
            worker::Event::Stopped => {
                self.core = None;
                self.finish_quit()
            }
        }
    }

    /// Opens or focuses the `kind` window.
    fn show(&mut self, kind: WindowKind) -> Vec<Effect> {
        match self.windows.get(kind) {
            _ if self.lifecycle != Lifecycle::Running => vec![],
            WindowState::Closed => {
                self.windows.set(kind, WindowState::Opening);
                vec![Effect::OpenWindow(kind)]
            }
            WindowState::Opening => vec![],
            // A background (dev/test) instance never takes focus.
            WindowState::Open(_) if self.options.background => vec![],
            WindowState::Open(id) => vec![Effect::FocusWindow(id)],
        }
    }

    fn create_tray(&mut self) -> Vec<Effect> {
        if self.lifecycle != Lifecycle::Running {
            return vec![];
        }
        let factory = match std::mem::replace(&mut self.tray, TrayState::Removed) {
            TrayState::Pending(factory) => factory,
            other => {
                self.tray = other;
                return vec![];
            }
        };
        match factory() {
            Ok(tray) => {
                self.tray = TrayState::Present(tray);
                self.refresh_tray();
                vec![]
            }
            Err(e) => {
                tracing::warn!(reason = %e, "running without a tray icon");
                self.tray = TrayState::Absent(e);
                self.show(WindowKind::Main)
            }
        }
    }

    /// Gives the tray what changed in its menu and status.
    fn refresh_tray(&mut self) {
        let TrayState::Present(tray) = &mut self.tray else {
            return;
        };
        let failed = self.save_error.is_some();
        let menu = tray::menu(failed, self.update.tray_item());
        if self.tray_menu.as_ref() != Some(&menu) {
            tray.set_menu(&menu);
            self.tray_menu = Some(menu);
        }
        let status = status::derive(self.os, failed);
        let change = StatusChange::between(self.tray_status.as_ref(), &status);
        if !change.is_empty() {
            tray.set_status(&change);
            self.tray_status = Some(status);
        }
    }

    fn on_tray(&mut self, event: &TrayEvent) -> Vec<Effect> {
        let action = match event {
            TrayEvent::Activate => Some(MenuAction::OpenWindow),
            TrayEvent::Menu(id) => MenuAction::parse(id),
        };
        let Some(action) = action else {
            tracing::debug!(?event, "tray item without action");
            return vec![];
        };
        match action {
            MenuAction::OpenWindow => self.show(WindowKind::Main),
            MenuAction::About => self.show(WindowKind::About),
            MenuAction::Update => self.show_update(),
            MenuAction::Quit => self.quit_by_user(),
        }
    }

    /// macOS: the Dock icon effect when its wanted state changed.
    fn dock_icon_effects(&mut self) -> Vec<Effect> {
        if self.os != Os::MacOs || self.lifecycle != Lifecycle::Running {
            return vec![];
        }
        let any_window = self.windows.any();
        let visible = tray::dock_icon_visible(self.settings.menu_bar_only, any_window);
        if self.dock_icon == Some(visible) {
            return vec![];
        }
        self.dock_icon = Some(visible);
        vec![Effect::SetDockIcon {
            visible,
            activate: visible && any_window && !self.options.background,
        }]
    }

    /// Closes the `kind` window if it is open, never quitting.
    fn close_kind(&mut self, kind: WindowKind) -> Vec<Effect> {
        match self.windows.get(kind) {
            WindowState::Open(id) => self.close(id, false),
            _ => vec![],
        }
    }

    fn close_window(&mut self, id: window::Id) -> Vec<Effect> {
        self.close(id, true)
    }

    fn close(&mut self, id: window::Id, quit_without_tray: bool) -> Vec<Effect> {
        let mut effects = vec![Effect::CloseWindow(id)];
        effects.extend(self.forget_window(id, quit_without_tray));
        effects
    }

    /// Without a tray, closing the main window quits (if `quit_without_tray`).
    fn forget_window(&mut self, id: window::Id, quit_without_tray: bool) -> Vec<Effect> {
        let Some(kind) = self.windows.kind_of(id) else {
            return vec![];
        };
        self.windows.set(kind, WindowState::Closed);
        if kind == WindowKind::Update {
            self.update.leave();
        }
        if kind == WindowKind::Main
            && quit_without_tray
            && matches!(self.tray, TrayState::Absent(_))
        {
            return self.quit();
        }
        vec![]
    }

    /// The core worker is the only settings writer; changes made before it is
    /// ready are sent once it is.
    fn save_settings(&mut self) {
        self.save_error = None;
        self.refresh_tray();
        let command = Command::SaveSettings(self.settings.clone());
        self.unsaved = self
            .core
            .as_ref()
            .is_none_or(|tx| tx.send(command).is_err());
    }

    /// Also while the app already quits for an update: then it stays closed.
    fn quit_by_user(&mut self) -> Vec<Effect> {
        self.update.after_quit = None;
        self.quit()
    }

    fn quit(&mut self) -> Vec<Effect> {
        if self.lifecycle != Lifecycle::Running {
            return vec![];
        }
        self.lifecycle = Lifecycle::Quitting;
        if let Some(instance) = &self.instance {
            instance.release();
        }
        let mut effects = Vec::new();
        for kind in WindowKind::ALL {
            if let WindowState::Open(id) = self.windows.get(kind) {
                effects.extend(self.close_window(id));
            }
        }
        effects.push(Effect::StartQuitTimer);
        // Without a core yet, `Ready` stops it.
        if self.core.is_some() {
            effects.extend(self.stop_core());
        }
        effects
    }

    /// Commands run in order, so pending settings writes finish before `Stopped`.
    fn stop_core(&mut self) -> Vec<Effect> {
        if self
            .core
            .as_ref()
            .is_some_and(|tx| tx.send(Command::Quit).is_ok())
        {
            vec![]
        } else {
            self.finish_quit()
        }
    }

    fn finish_quit(&mut self) -> Vec<Effect> {
        if self.lifecycle != Lifecycle::Quitting {
            return vec![];
        }
        self.lifecycle = Lifecycle::Done;
        // Removes the icon before the process exits.
        self.tray = TrayState::Removed;
        let mut effects: Vec<_> = self.update.after_quit().into_iter().collect();
        effects.push(if self.terminate_pending {
            Effect::ReplyTerminate
        } else {
            Effect::Exit
        });
        effects
    }

    /// Turns effects into iced tasks.
    pub fn perform(&mut self, effects: Vec<Effect>) -> Task<Message> {
        Task::batch(effects.into_iter().map(|effect| {
            match effect {
                Effect::OpenWindow(kind) => {
                    let (id, open) = window::open(kind.settings());
                    self.origins.shown(id, focus::front_app());
                    open.map(move |id| Message::WindowOpened(kind, id))
                }
                Effect::SetWindowIcon(id) => set_window_icon(id),
                Effect::FocusWindow(id) => {
                    self.origins.shown(id, focus::front_app());
                    window::gain_focus(id)
                }
                Effect::CloseWindow(id) => match self.origins.take(id) {
                    Some(app) if self.windows.any() => Task::future(focus::go_back(app))
                        .discard()
                        .chain(window::close(id)),
                    _ => window::close(id),
                },
                Effect::DetectTheme => Task::perform(
                    async {
                        tokio::task::spawn_blocking(theme::detect)
                            .await
                            .unwrap_or(Theme::Light)
                    },
                    Message::OsThemeDetected,
                ),
                Effect::ReturnFocus => {
                    #[cfg(target_os = "macos")]
                    lurky_platform::macos::restore_frontmost_app();
                    Task::none()
                }
                Effect::StartQuitTimer => {
                    Task::perform(tokio::time::sleep(QUIT_TIMEOUT), |()| Message::QuitTimedOut)
                }
                Effect::Exit => iced::exit(),
                Effect::ReplyTerminate => {
                    // AppKit exits the process inside this call; `run` never returns.
                    tracing::info!("exiting");
                    crate::logging::flush();
                    #[cfg(target_os = "macos")]
                    lurky_platform::macos::reply_to_terminate();
                    Task::none()
                }
                Effect::ApplyStartAtLogin(enabled) => {
                    Task::perform(apply_start_at_login(enabled), Message::StartAtLoginApplied)
                }
                Effect::Notify(notice) => Task::future(async move {
                    // Blocks on a slow notification service.
                    let show = move || notify::show(APP_ID, ui::APP_NAME, &notice);
                    let _ = tokio::task::spawn_blocking(show).await;
                })
                .discard(),
                Effect::OpenUrl(url) => {
                    if let Err(e) = open::that_detached(&url) {
                        tracing::warn!(%url, error = %e, "opening link failed");
                    }
                    Task::none()
                }
                Effect::CheckForUpdates => self.update.check_task(),
                Effect::DownloadUpdate(update) => self.update.download_task(update),
                Effect::InstallUpdate(kind, file) => self.update.install_task(kind, file),
                Effect::StartAfterQuit(after_quit) => {
                    if let Err(e) = after_quit.spawn() {
                        tracing::error!(error = %e, "starting the new version failed");
                        notify::show(APP_ID, ui::APP_NAME, &ui::update::not_started());
                    }
                    Task::none()
                }
                Effect::CreateTray => Task::done(Message::CreateTray),
                Effect::SetDockIcon { visible, activate } => {
                    #[cfg(target_os = "macos")]
                    lurky_platform::macos::set_dock_icon(visible, activate);
                    #[cfg(not(target_os = "macos"))]
                    let _ = (visible, activate);
                    Task::none()
                }
            }
        }))
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let core = Subscription::run_with(self.store.clone(), |store| worker::run(store.clone()))
            .map(Message::Core);
        let windows = [
            window::close_requests().map(Message::CloseRequested),
            window::close_events().map(Message::WindowClosed),
            window::events().filter_map(|(id, event)| match event {
                window::Event::Focused => Some(Message::WindowFocused(id)),
                window::Event::Unfocused if cfg!(target_os = "macos") => {
                    Some(Message::WindowUnfocused(id))
                }
                window::Event::Rescaled(_) if cfg!(windows) => Some(Message::WindowRescaled(id)),
                _ => None,
            }),
        ];
        // On macOS Cmd+Q belongs to the app menu and arrives as `TerminateRequested`.
        #[cfg(not(target_os = "macos"))]
        let keys = Some(iced::keyboard::listen().filter_map(quit_shortcut));
        #[cfg(target_os = "macos")]
        let keys = None;
        let updates = self
            .checks_for_updates()
            .then(|| Subscription::run(update::ticks));
        Subscription::batch([core].into_iter().chain(windows).chain(keys).chain(updates))
    }

    pub fn title(&self, id: window::Id) -> String {
        self.windows
            .kind_of(id)
            .unwrap_or(WindowKind::Main)
            .title()
            .to_owned()
    }

    /// A window not (or no longer) tracked, between opening and
    /// `WindowOpened` or while closing, stays empty.
    pub fn view(&self, id: window::Id) -> Element<'_, Message> {
        match self.windows.kind_of(id) {
            Some(WindowKind::Main) => self.main_view(),
            Some(WindowKind::About) => ui::about::view(),
            Some(WindowKind::Update) => ui::update::window(&self.update.phase),
            None => iced::widget::space().into(),
        }
    }

    fn main_view(&self) -> Element<'_, Message> {
        ui::main_window(&ui::MainView {
            settings: &self.settings,
            start_at_login_error: self.start_at_login_error.as_deref(),
            save_error: self.save_error.as_deref(),
            menu_bar_only_setting: self.os == Os::MacOs,
            updates: self.update.is_offered(),
            tray_hint: match &self.tray {
                TrayState::Absent(reason) => Some(tray::no_tray_hint(reason)),
                _ => None,
            },
        })
    }
}

/// The app icon for window creation: the window shows before
/// [`Effect::SetWindowIcon`] runs.
#[cfg(windows)]
fn creation_icon() -> Option<window::Icon> {
    let asset = lurky_platform::tray::icons::Asset {
        png: include_bytes!("../../../packaging/icons/hicolor/32x32/apps/com.example.lurky.png"),
        template: false,
    };
    asset
        .decode()
        .and_then(|rgba| {
            window::icon::from_rgba(rgba.pixels, rgba.width, rgba.height).map_err(|e| e.to_string())
        })
        .inspect_err(|e| tracing::warn!("window icon: {e}"))
        .ok()
}

/// Gives window `id` the exe's embedded icon on Windows (see
/// [`lurky_platform::windows::set_window_icon`]).
#[cfg(windows)]
fn set_window_icon(id: window::Id) -> Task<Message> {
    use window::raw_window_handle::RawWindowHandle;
    window::run(id, |w| {
        if let Ok(RawWindowHandle::Win32(h)) = w.window_handle().map(|h| h.as_raw()) {
            if let Err(e) = lurky_platform::windows::set_window_icon(h.hwnd.get()) {
                tracing::warn!("window icon: {e}");
            }
        } else {
            tracing::warn!("window icon: no Win32 window handle");
        }
    })
    .discard()
}

#[cfg(not(windows))]
fn set_window_icon(_: window::Id) -> Task<Message> {
    Task::none()
}

async fn apply_start_at_login(enabled: bool) -> Result<(), String> {
    tokio::task::spawn_blocking(move || crate::reconcile_start_at_login(enabled))
        .await
        .map_err(|e| e.to_string())?
        .map(drop)
        .map_err(|e| e.to_string())
}

#[cfg(not(target_os = "macos"))]
fn quit_shortcut(event: iced::keyboard::Event) -> Option<Message> {
    match event {
        iced::keyboard::Event::KeyPressed { key, modifiers, .. }
            if is_quit_shortcut(&key, modifiers) =>
        {
            Some(Message::Quit)
        }
        _ => None,
    }
}

/// Ctrl+Q (Windows, Linux).
pub fn is_quit_shortcut(key: &iced::keyboard::Key, modifiers: iced::keyboard::Modifiers) -> bool {
    use iced::keyboard::{Key, Modifiers};
    modifiers == Modifiers::CTRL
        && matches!(key.as_ref(), Key::Character(c) if c.eq_ignore_ascii_case("q"))
}

#[cfg(test)]
mod tests {
    use futures::StreamExt;
    use iced::keyboard::key::Named;
    use iced::keyboard::{Key, Modifiers};

    use super::*;

    /// Linux rules (no Dock icon), so results are the same on every OS.
    fn deps(dir: &tempfile::TempDir) -> Deps {
        Deps {
            os: Os::Linux,
            ..Deps::new(SettingsStore::new(dir.path().join("settings.toml")))
        }
    }

    fn app() -> (App, tempfile::TempDir) {
        let dir = tempfile::tempdir().unwrap();
        (App::new(deps(&dir)), dir)
    }

    fn pick(app: &mut App, id: &str) -> Vec<Effect> {
        app.update(Message::Tray(TrayEvent::Menu(id.into())))
    }

    /// The `kind` window requested earlier finished opening.
    fn opened(app: &mut App, kind: WindowKind) -> window::Id {
        let id = window::Id::unique();
        app.update(Message::WindowOpened(kind, id));
        id
    }

    /// Opens the main window and returns its id.
    fn open(app: &mut App) -> window::Id {
        assert_eq!(
            app.update(Message::Activate),
            [Effect::OpenWindow(WindowKind::Main)]
        );
        let id = window::Id::unique();
        assert_eq!(
            app.update(Message::WindowOpened(WindowKind::Main, id)),
            [
                Effect::SetWindowIcon(id),
                Effect::DetectTheme,
                Effect::FocusWindow(id)
            ]
        );
        id
    }

    fn with_core(app: &mut App) -> tokio::sync::mpsc::UnboundedReceiver<Command> {
        let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
        assert_eq!(app.update(Message::Core(worker::Event::Ready(tx))), []);
        rx
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn windows_use_the_desktop_entry_id() {
        for kind in WindowKind::ALL {
            assert_eq!(
                kind.settings().platform_specific.application_id,
                lurky_core::dirs::APP_ID
            );
        }
    }

    #[test]
    fn boot_opens_window_and_reconciles_login_item() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            App::boot(deps(&dir)).1,
            [Effect::CreateTray, Effect::OpenWindow(WindowKind::Main)]
        );

        let mut managed = deps(&dir);
        managed.options.manage_login_items = true;
        managed.settings.start_at_login = true;
        assert_eq!(
            App::boot(managed).1,
            [
                Effect::CreateTray,
                Effect::OpenWindow(WindowKind::Main),
                Effect::ApplyStartAtLogin(true)
            ]
        );
    }

    #[test]
    fn opening_window_is_not_duplicated() {
        let (mut app, _dir) = app();
        assert_eq!(
            app.update(Message::Activate),
            [Effect::OpenWindow(WindowKind::Main)]
        );
        assert_eq!(app.window(WindowKind::Main), WindowState::Opening);
        assert_eq!(app.update(Message::Reopen), []);
    }

    #[test]
    fn activate_and_reopen_open_or_focus_window() {
        for message in [Message::Activate, Message::Reopen] {
            let (mut app, _dir) = app();
            assert_eq!(
                app.update(message.clone()),
                [Effect::OpenWindow(WindowKind::Main)]
            );
            let id = window::Id::unique();
            app.update(Message::WindowOpened(WindowKind::Main, id));
            assert_eq!(app.update(message), [Effect::FocusWindow(id)]);
        }
    }

    #[test]
    fn background_launch_never_takes_focus() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::new(Deps {
            options: Options {
                background: true,
                ..Options::default()
            },
            ..deps(&dir)
        });
        app.update(Message::Activate);
        let id = window::Id::unique();
        assert_eq!(
            app.update(Message::WindowOpened(WindowKind::Main, id)),
            [
                Effect::SetWindowIcon(id),
                Effect::DetectTheme,
                Effect::ReturnFocus
            ]
        );
        assert_eq!(app.update(Message::Activate), []);
    }

    #[test]
    fn close_request_closes_window_and_keeps_running() {
        let (mut app, _dir) = app();
        let id = open(&mut app);
        assert_eq!(
            app.update(Message::CloseRequested(id)),
            [Effect::CloseWindow(id)]
        );
        assert_eq!(app.window(WindowKind::Main), WindowState::Closed);
        // Still running: a relaunch creates a new window.
        assert_eq!(
            app.update(Message::Activate),
            [Effect::OpenWindow(WindowKind::Main)]
        );
    }

    #[test]
    fn close_main_window_closes_only_when_open() {
        let (mut app, _dir) = app();
        assert_eq!(app.update(Message::CloseWindow(WindowKind::Main)), []);
        let id = open(&mut app);
        assert_eq!(
            app.update(Message::CloseWindow(WindowKind::Main)),
            [Effect::CloseWindow(id)]
        );
    }

    #[test]
    fn window_closed_elsewhere_is_tracked() {
        let (mut app, _dir) = app();
        let id = open(&mut app);
        app.update(Message::WindowClosed(id));
        assert_eq!(app.window(WindowKind::Main), WindowState::Closed);
    }

    #[test]
    fn theme_follows_detection() {
        let (mut app, _dir) = app();
        assert_eq!(app.theme(), None);
        app.update(Message::OsThemeDetected(Theme::Dark));
        assert_eq!(app.theme(), Some(Theme::Dark));
    }

    #[test]
    fn rescaled_window_gets_its_icon_again() {
        let (mut app, _dir) = app();
        let id = window::Id::unique();
        assert_eq!(
            app.update(Message::WindowRescaled(id)),
            [Effect::SetWindowIcon(id)]
        );
    }

    /// Otherwise closing it would bring back an app used before the last one.
    #[test]
    fn leaving_a_window_forgets_where_it_was_opened_from() {
        let (mut app, _dir) = app();
        let id = window::Id::unique();
        app.origins.shown(id, Some(7));
        app.update(Message::WindowFocused(id));
        assert_eq!(app.update(Message::WindowUnfocused(id)), []);
        app.update(Message::WindowFocused(id));
        assert_eq!(app.origins.take(id), None);
    }

    #[test]
    fn focus_rereads_os_theme_only_for_system_setting() {
        let (mut app, _dir) = app();
        let id = window::Id::unique();
        assert_eq!(
            app.update(Message::WindowFocused(id)),
            [Effect::DetectTheme]
        );
        let _rx = with_core(&mut app);
        app.update(Message::ThemeChanged(ThemePreference::Light));
        assert_eq!(app.update(Message::WindowFocused(id)), []);
        assert_eq!(
            app.update(Message::WindowOpened(WindowKind::Main, id)),
            [Effect::SetWindowIcon(id), Effect::FocusWindow(id)]
        );
    }

    #[test]
    fn theme_change_applies_and_saves() {
        let (mut app, _dir) = app();
        let mut rx = with_core(&mut app);
        app.update(Message::OsThemeDetected(Theme::Light));
        assert_eq!(app.update(Message::ThemeChanged(ThemePreference::Dark)), []);
        assert_eq!(app.theme(), Some(Theme::Dark));
        assert_eq!(
            rx.try_recv().unwrap(),
            Command::SaveSettings(Settings {
                theme: ThemePreference::Dark,
                ..Settings::default()
            })
        );
        assert_eq!(
            app.update(Message::ThemeChanged(ThemePreference::System)),
            [Effect::DetectTheme]
        );
        assert_eq!(app.theme(), Some(Theme::Light));
    }

    #[test]
    fn quit_waits_for_core_then_exits() {
        let (mut app, _dir) = app();
        let mut rx = with_core(&mut app);
        let id = open(&mut app);
        assert_eq!(
            app.update(Message::Quit),
            [Effect::CloseWindow(id), Effect::StartQuitTimer]
        );
        assert_eq!(rx.try_recv().unwrap(), Command::Quit);
        assert_eq!(
            app.update(Message::Core(worker::Event::Stopped)),
            [Effect::Exit]
        );
        assert_eq!(app.update(Message::QuitTimedOut), []);
        assert_eq!(app.update(Message::Quit), []);
        assert_eq!(app.update(Message::Activate), []);
    }

    #[test]
    fn quit_releases_single_instance() {
        let dir = tempfile::tempdir().unwrap();
        let instance = InstanceHandle::default();
        let mut app = App::new(Deps {
            instance: Some(instance.clone()),
            ..deps(&dir)
        });
        assert!(!instance.is_released());
        app.update(Message::Quit);
        assert!(instance.is_released());
    }

    #[test]
    fn quit_before_core_ready_stops_core_once_ready() {
        let (mut app, _dir) = app();
        app.update(Message::StartAtLoginToggled(true));
        assert_eq!(app.update(Message::Quit), [Effect::StartQuitTimer]);
        let mut rx = with_core(&mut app);
        assert_eq!(
            rx.try_recv().unwrap(),
            Command::SaveSettings(Settings {
                start_at_login: true,
                ..Settings::default()
            })
        );
        assert_eq!(rx.try_recv().unwrap(), Command::Quit);
    }

    #[test]
    fn window_opening_during_quit_is_closed() {
        let (mut app, _dir) = app();
        let _rx = with_core(&mut app);
        app.update(Message::Activate);
        app.update(Message::Quit);
        let id = window::Id::unique();
        assert_eq!(
            app.update(Message::WindowOpened(WindowKind::Main, id)),
            [Effect::CloseWindow(id)]
        );
    }

    #[test]
    fn save_failure_is_shown_until_next_save() {
        let (mut app, _dir) = app();
        let _rx = with_core(&mut app);
        app.update(Message::Core(worker::Event::SaveFailed("disk full".into())));
        assert_eq!(app.save_error.as_deref(), Some("disk full"));
        app.update(Message::ThemeChanged(ThemePreference::Dark));
        assert_eq!(app.save_error, None);
    }

    #[test]
    fn quit_with_dead_core_exits() {
        let (mut app, _dir) = app();
        drop(with_core(&mut app));
        assert_eq!(
            app.update(Message::Quit),
            [Effect::StartQuitTimer, Effect::Exit]
        );
    }

    #[test]
    fn quit_timeout_exits() {
        let (mut app, _dir) = app();
        let _rx = with_core(&mut app);
        app.update(Message::Quit);
        assert_eq!(app.update(Message::QuitTimedOut), [Effect::Exit]);
    }

    #[test]
    fn macos_terminate_replies_instead_of_exit() {
        let (mut app, _dir) = app();
        let _rx = with_core(&mut app);
        assert_eq!(
            app.update(Message::TerminateRequested),
            [Effect::StartQuitTimer]
        );
        assert_eq!(
            app.update(Message::Core(worker::Event::Stopped)),
            [Effect::ReplyTerminate]
        );
    }

    #[test]
    fn terminate_after_quit_finished_is_answered() {
        let (mut app, _dir) = app();
        app.update(Message::Quit);
        app.update(Message::QuitTimedOut);
        assert_eq!(
            app.update(Message::TerminateRequested),
            [Effect::ReplyTerminate]
        );
    }

    #[test]
    fn toggle_start_at_login_saves_via_core_and_applies() {
        let dir = tempfile::tempdir().unwrap();
        let mut app = App::new(Deps {
            options: Options {
                manage_login_items: true,
                ..Options::default()
            },
            ..deps(&dir)
        });
        let mut rx = with_core(&mut app);
        assert_eq!(
            app.update(Message::StartAtLoginToggled(true)),
            [Effect::ApplyStartAtLogin(true)]
        );
        assert!(app.settings().start_at_login);
        assert_eq!(
            rx.try_recv().unwrap(),
            Command::SaveSettings(Settings {
                start_at_login: true,
                ..Settings::default()
            })
        );
    }

    #[test]
    fn toggle_in_isolated_profile_leaves_login_items_alone() {
        let (mut app, _dir) = app();
        let _rx = with_core(&mut app);
        assert_eq!(app.update(Message::StartAtLoginToggled(true)), []);
    }

    #[test]
    fn quit_shortcut_is_ctrl_q() {
        let q = Key::Character("q".into());
        assert!(is_quit_shortcut(&q, Modifiers::CTRL));
        assert!(is_quit_shortcut(
            &Key::Character("Q".into()),
            Modifiers::CTRL
        ));
        assert!(!is_quit_shortcut(&q, Modifiers::CTRL | Modifiers::SHIFT));
        assert!(!is_quit_shortcut(&q, Modifiers::empty()));
        assert!(!is_quit_shortcut(
            &Key::Named(Named::Escape),
            Modifiers::CTRL
        ));
    }

    #[tokio::test]
    async fn ping_round_trips_through_core() {
        let (mut app, _dir) = app();
        let mut events = Box::pin(worker::run(app.store.clone()));
        let ready = events.next().await.unwrap();
        let worker::Event::Ready(tx) = &ready else {
            panic!("first event must be Ready");
        };
        tx.send(Command::Ping).unwrap();
        app.update(Message::Core(ready));
        app.update(Message::Core(events.next().await.unwrap()));
        assert_eq!(app.core_state().pings, 1);
    }

    fn finds(app: &App, id: window::Id, text: &str) -> bool {
        iced_test::simulator(app.view(id)).find(text).is_ok()
    }

    #[test]
    fn window_kinds_index_in_declaration_order() {
        for (i, kind) in WindowKind::ALL.into_iter().enumerate() {
            assert_eq!(kind as usize, i);
        }
    }

    #[test]
    fn untracked_window_is_empty() {
        let (app, _dir) = app();
        let id = window::Id::unique();
        assert!(!finds(&app, id, ui::APP_NAME));
        assert_eq!(app.title(id), ui::APP_NAME);
    }

    fn open_about(app: &mut App) -> window::Id {
        assert_eq!(
            app.update(Message::ShowWindow(WindowKind::About)),
            [Effect::OpenWindow(WindowKind::About)]
        );
        assert_eq!(
            app.update(Message::ShowWindow(WindowKind::About)),
            [],
            "already opening"
        );
        opened(app, WindowKind::About)
    }

    #[test]
    fn about_window_opens_alone_and_closes() {
        let (mut app, _dir) = app();
        let id = open_about(&mut app);
        assert_eq!(
            app.window(WindowKind::Main),
            WindowState::Closed,
            "main window untouched"
        );
        assert_eq!(app.title(id), ui::about::TITLE);
        let version = format!("Version {}", env!("CARGO_PKG_VERSION"));
        assert!(finds(&app, id, &version), "About shows {version}");
        assert_eq!(
            app.update(Message::ShowWindow(WindowKind::About)),
            [Effect::FocusWindow(id)]
        );

        let mut ui = iced_test::simulator(app.view(id));
        ui.click("Close").unwrap();
        for message in ui.into_messages() {
            assert_eq!(app.update(message), [Effect::CloseWindow(id)]);
        }
        assert_eq!(app.lifecycle, Lifecycle::Running);
        assert_eq!(
            app.update(Message::ShowWindow(WindowKind::About)),
            [Effect::OpenWindow(WindowKind::About)]
        );
    }

    #[test]
    fn quit_closes_every_window() {
        let (mut app, _dir) = app();
        let main = open(&mut app);
        let about = open_about(&mut app);
        let effects = app.update(Message::Quit);
        assert!(effects.contains(&Effect::CloseWindow(main)), "{effects:?}");
        assert!(effects.contains(&Effect::CloseWindow(about)), "{effects:?}");
    }

    mod tray;
    mod update;
}
