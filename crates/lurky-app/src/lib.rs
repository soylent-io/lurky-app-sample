//! Lurky desktop app: startup, lifecycle and UI.

pub mod app;
pub mod logging;
pub mod status;
pub mod theme;
pub mod tray;
pub mod ui;
mod updates;

use std::process::ExitCode;
use std::sync::{Arc, Mutex};

use iced::Task;
use lurky_core::dirs::{APP_ID, AppDirs};
use lurky_core::launch::LaunchOptions;
use lurky_core::settings::SettingsStore;
use lurky_platform::autostart::{self, AutoLaunchItems};
use lurky_platform::single_instance::{self, Instance, InstanceKey, Request};

use crate::app::{App, Deps, Message, Options};

pub fn run() -> ExitCode {
    let launch = LaunchOptions::from_env();
    let (dirs, key) = match locations(&launch) {
        Ok(locations) => locations,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::FAILURE;
        }
    };

    let (primary, instance_error) = match single_instance::acquire(&key) {
        Ok(Instance::Secondary) => return ExitCode::SUCCESS,
        Ok(Instance::Primary(primary)) => (Some(primary), None),
        Err(e) => (None, Some(e)),
    };

    if let Err(e) = logging::init(&dirs.log_dir()) {
        eprintln!("file logging disabled: {e}");
    }
    tracing::info!(version = ui::about::VERSION, ?launch, "starting");
    // Logged only now: there is no console on Windows.
    if let Some(e) = instance_error {
        eprintln!("single-instance check failed, continuing: {e}");
        tracing::warn!(error = %e, "single-instance check failed, continuing");
    }

    let store = SettingsStore::new(dirs.settings_file());
    let settings = store.load();

    // OS events (second launch, tray, macOS Dock/Quit) arrive on other threads.
    let (tx, rx) = futures::channel::mpsc::unbounded();
    let is_primary = primary.is_some();
    let instance = primary.and_then(|primary| {
        let tx = tx.clone();
        primary
            .serve(move |request| {
                let message = match request {
                    Request::Activate => Message::Activate,
                    Request::CloseWindow => Message::CloseWindow(app::WindowKind::Main),
                };
                let _ = tx.unbounded_send(message);
            })
            .inspect_err(|e| tracing::warn!(error = %e, "single-instance listener failed"))
            .ok()
    });
    #[cfg(target_os = "macos")]
    if launch.background {
        lurky_platform::macos::remember_frontmost_app();
    }
    // Another instance, or the one of another profile, may be installing an update.
    let clean = is_primary && launch.profile_dir.is_none();
    let updates = updater(&dirs, launch.update_url.clone(), clean);
    let os_events = Arc::new(Mutex::new(Some(rx)));

    let result = iced::daemon(
        move || {
            #[cfg(target_os = "macos")]
            install_macos_hooks(tx.clone());
            let (mut app, effects) = App::boot(Deps {
                store: store.clone(),
                settings: settings.clone(),
                options: Options {
                    manage_login_items: launch.profile_dir.is_none(),
                    background: launch.background,
                },
                instance: instance.clone(),
                tray: tray_factory(tx.clone()),
                os: lurky_core::os::Os::current(),
                updates: Some(updates.clone()),
            });
            let events = os_events.lock().ok().and_then(|mut rx| rx.take());
            let task = Task::batch(
                [app.perform(effects)]
                    .into_iter()
                    .chain(events.map(Task::stream)),
            );
            (app, task)
        },
        |app: &mut App, message| {
            let effects = app.update(message);
            app.perform(effects)
        },
        App::view,
    )
    .title(App::title)
    .theme(|app: &App, _| app.theme())
    .subscription(App::subscription)
    .run();

    let code = match result {
        Ok(()) => {
            tracing::info!("exiting");
            ExitCode::SUCCESS
        }
        Err(e) => {
            tracing::error!(error = %e, "UI failed");
            eprintln!("UI failed: {e}");
            ExitCode::FAILURE
        }
    };
    logging::flush();
    code
}

fn locations(launch: &LaunchOptions) -> Result<(AppDirs, InstanceKey), String> {
    if let Some(profile) = &launch.profile_dir {
        std::fs::create_dir_all(profile)
            .map_err(|e| format!("cannot create profile dir {}: {e}", profile.display()))?;
        return Ok((
            AppDirs::in_profile(profile),
            InstanceKey::in_profile(APP_ID, profile),
        ));
    }
    let dirs = AppDirs::system().ok_or("cannot determine the home directory")?;
    // Socket fallback location on Linux without `XDG_RUNTIME_DIR`.
    let _ = std::fs::create_dir_all(&dirs.data_dir);
    let key = InstanceKey::for_app(APP_ID, &dirs.data_dir);
    Ok((dirs, key))
}

/// `clean`: also remove what an earlier update left.
fn updater(dirs: &AppDirs, url: Option<String>, clean: bool) -> Arc<updates::Releases> {
    let updates = Arc::new(updates::Releases::new(dirs, url));
    if clean {
        let cleaner = updates.clone();
        std::thread::spawn(move || cleaner.clean());
    }
    updates
}

/// Makes the OS login item (named by the app id) match the setting. Blocking.
pub(crate) fn reconcile_start_at_login(enabled: bool) -> std::io::Result<autostart::Reconciled> {
    let items = AutoLaunchItems::for_current_exe(APP_ID)?;
    let change = autostart::reconcile(enabled, &items)?;
    if change != autostart::Reconciled::Unchanged {
        tracing::info!(?change, "login item reconciled with settings");
    }
    Ok(change)
}

/// The platform tray, with its events sent into the OS event channel. Runs
/// once the event loop does, so it also completes the macOS app menu.
fn tray_factory(tx: futures::channel::mpsc::UnboundedSender<Message>) -> app::TrayFactory {
    Box::new(move || {
        #[cfg(target_os = "macos")]
        lurky_platform::macos::extend_app_menu(ui::update::CHECK);
        let config = lurky_platform::tray::Config {
            id: ui::SHORT_NAME.to_owned(),
            tooltip: ui::APP_NAME.to_owned(),
            icon: status::icon(lurky_core::os::Os::current(), false),
        };
        lurky_platform::tray::create(&config, move |event| {
            let _ = tx.unbounded_send(Message::Tray(event));
        })
    })
}

#[cfg(target_os = "macos")]
fn install_macos_hooks(tx: futures::channel::mpsc::UnboundedSender<Message>) {
    use lurky_platform::macos::{AppEvent, install_app_hooks};
    install_app_hooks(move |event| {
        let message = match event {
            AppEvent::Reopen => Message::Reopen,
            AppEvent::TerminateRequested => Message::TerminateRequested,
            AppEvent::CheckForUpdates => Message::CheckForUpdates,
        };
        let _ = tx.unbounded_send(message);
    });
}
