//! Tray and menu bar lifecycle.

use std::sync::{Arc, Mutex};

use super::*;

struct Setup {
    app: App,
    boot: Vec<Effect>,
    menus: Arc<Mutex<Vec<TrayMenu>>>,
    changes: Arc<Mutex<Vec<StatusChange>>>,
    _dir: tempfile::TempDir,
}

/// An app whose tray factory records menus and status, or fails with `tray`'s error.
fn tray_app(os: Os, tray: Result<(), Unavailable>, settings: Settings) -> Setup {
    let dir = tempfile::tempdir().unwrap();
    let recorder = Recorder::default();
    let menus = recorder.menus.clone();
    let changes = recorder.changes.clone();
    let deps = Deps {
        settings,
        os,
        tray: Box::new(move || tray.map(|()| Box::new(recorder) as Box<dyn Tray>)),
        ..deps(&dir)
    };
    let (app, boot) = App::boot(deps);
    Setup {
        app,
        boot,
        menus,
        changes,
        _dir: dir,
    }
}

/// Linux, tray created.
fn linux() -> Setup {
    let mut s = tray_app(Os::Linux, Ok(()), Settings::default());
    s.app.update(Message::CreateTray);
    s
}

fn last_menu(s: &Setup) -> TrayMenu {
    s.menus
        .lock()
        .unwrap()
        .last()
        .cloned()
        .expect("a menu was set")
}

/// The menu's summary line.
fn summary_line(s: &Setup) -> String {
    let menu = last_menu(s);
    let item = menu.items.iter().find(|i| i.id == "summary");
    item.expect("a summary line").label.clone()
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

fn hidden_dock() -> Effect {
    Effect::SetDockIcon {
        visible: false,
        activate: false,
    }
}

fn shown_dock(activate: bool) -> Effect {
    Effect::SetDockIcon {
        visible: true,
        activate,
    }
}

#[test]
fn tray_is_created_by_the_first_message_after_boot() {
    let dir = tempfile::tempdir().unwrap();
    let created = Arc::new(Mutex::new(0));
    let count = created.clone();
    let (mut app, effects) = App::boot(Deps {
        tray: Box::new(move || {
            *count.lock().unwrap() += 1;
            Ok(Box::new(Recorder::default()))
        }),
        ..deps(&dir)
    });
    assert_eq!(effects[0], Effect::CreateTray);
    assert_eq!(*created.lock().unwrap(), 0, "not created in boot");
    assert!(matches!(app.tray, TrayState::Pending(_)));

    app.update(Message::CreateTray);
    app.update(Message::CreateTray);
    assert_eq!(*created.lock().unwrap(), 1, "created once");
    assert!(matches!(app.tray, TrayState::Present(_)));
}

#[test]
fn menu_and_status_follow_save_errors_and_skip_identical_updates() {
    let mut s = linux();
    let _rx = with_core(&mut s.app);
    assert_eq!(summary_line(&s), "Ready");
    let first = s.changes.lock().unwrap()[0].clone();
    assert_eq!(first.icon, Some(status::icon(Os::Linux, false)));
    assert_eq!(first.title, Some(None));
    assert_eq!(first.tooltip.as_deref(), Some("Lurky - Sample App — Ready"));

    s.app
        .update(Message::Core(worker::Event::SaveFailed("disk full".into())));
    assert_eq!(summary_line(&s), "Settings not saved");
    let badge = s.changes.lock().unwrap().last().cloned().unwrap();
    assert_eq!(
        badge,
        StatusChange {
            icon: Some(status::icon(Os::Linux, true)),
            tooltip: Some("Lurky - Sample App — Settings not saved".into()),
            ..StatusChange::default()
        }
    );

    // The next save clears the badge; repeating it changes nothing.
    s.app.update(Message::ThemeChanged(ThemePreference::Dark));
    assert_eq!(summary_line(&s), "Ready");
    let (menus, changes) = (
        s.menus.lock().unwrap().len(),
        s.changes.lock().unwrap().len(),
    );
    s.app.update(Message::ThemeChanged(ThemePreference::Light));
    assert_eq!(s.menus.lock().unwrap().len(), menus, "no repeated menu");
    assert_eq!(s.changes.lock().unwrap().len(), changes, "no empty change");
}

#[test]
fn menu_actions_open_the_window_show_about_and_quit() {
    let mut s = linux();
    assert_eq!(
        s.boot[1],
        Effect::OpenWindow(WindowKind::Main),
        "opening since boot"
    );
    assert_eq!(pick(&mut s.app, "open"), [], "already opening");
    let id = opened(&mut s.app, WindowKind::Main);
    assert_eq!(pick(&mut s.app, "open"), [Effect::FocusWindow(id)]);
    assert_eq!(
        s.app.update(Message::Tray(TrayEvent::Activate)),
        [Effect::FocusWindow(id)],
        "a click on the icon"
    );
    assert_eq!(pick(&mut s.app, "summary"), [], "no action");

    assert_eq!(
        pick(&mut s.app, "about"),
        [Effect::OpenWindow(WindowKind::About)]
    );

    let effects = pick(&mut s.app, "quit");
    assert!(effects.contains(&Effect::StartQuitTimer), "{effects:?}");
    assert_eq!(pick(&mut s.app, "about"), [], "no About while quitting");
}

#[test]
fn quitting_removes_the_tray() {
    let mut s = linux();
    s.app.update(Message::Quit);
    s.app.update(Message::QuitTimedOut);
    assert!(matches!(s.app.tray, TrayState::Removed));
}

#[test]
fn close_with_tray_keeps_running() {
    let mut s = linux();
    let id = opened(&mut s.app, WindowKind::Main);
    assert_eq!(
        s.app.update(Message::CloseRequested(id)),
        [Effect::CloseWindow(id)]
    );
    assert_eq!(s.app.lifecycle, Lifecycle::Running);
}

#[test]
fn without_tray_the_window_opens_and_closing_it_quits() {
    let no_host = || Err(Unavailable::NoHost("no watcher".into()));
    // Every way the main window closes quits.
    for close in [Message::CloseRequested, Message::WindowClosed] {
        let mut s = tray_app(Os::Linux, no_host(), Settings::default());
        assert_eq!(s.app.update(Message::CreateTray), [], "opening since boot");
        let id = opened(&mut s.app, WindowKind::Main);
        let effects = s.app.update(close(id));
        assert!(effects.contains(&Effect::StartQuitTimer), "{effects:?}");
        assert_eq!(s.app.lifecycle, Lifecycle::Quitting);
    }
    // The footprint tool's close-window request only closes.
    let mut s = tray_app(Os::Linux, no_host(), Settings::default());
    s.app.update(Message::CreateTray);
    let id = opened(&mut s.app, WindowKind::Main);
    assert_eq!(
        s.app.update(Message::CloseWindow(WindowKind::Main)),
        [Effect::CloseWindow(id)]
    );
    assert_eq!(s.app.lifecycle, Lifecycle::Running);

    // macOS menu-bar-only opens no window at launch; without a tray it must.
    let mut s = tray_app(Os::MacOs, no_host(), Settings::default());
    assert_eq!(s.boot, [Effect::CreateTray]);
    assert_eq!(
        s.app.update(Message::CreateTray),
        [shown_dock(true), Effect::OpenWindow(WindowKind::Main)]
    );
}

#[test]
fn about_and_quit_buttons_only_without_tray() {
    for (tray, buttons) in [
        (Ok(()), false),
        (Err(Unavailable::NoHost("no watcher".into())), true),
    ] {
        let mut s = tray_app(Os::Linux, tray, Settings::default());
        s.app.update(Message::CreateTray);
        let id = opened(&mut s.app, WindowKind::Main);
        for label in ["About", "Quit"] {
            assert_eq!(finds(&s.app, id, label), buttons, "{label}");
        }
    }
}

#[test]
fn settings_explain_a_missing_tray() {
    let failed =
        "The tray icon could not be shown (no D-Bus), so Lurky quits when its window is closed.";
    for (tray, hint) in [
        (Ok(()), None),
        (
            Err(Unavailable::NoHost("no watcher".into())),
            Some(crate::tray::NO_TRAY_HINT),
        ),
        (Err(Unavailable::Failed("no D-Bus".into())), Some(failed)),
    ] {
        let mut s = tray_app(Os::Linux, tray, Settings::default());
        s.app.update(Message::CreateTray);
        let id = opened(&mut s.app, WindowKind::Main);
        for text in [crate::tray::NO_TRAY_HINT, failed] {
            assert_eq!(finds(&s.app, id, text), hint == Some(text), "{text}");
        }
        assert!(!finds(&s.app, id, ui::MENU_BAR_ONLY), "macOS only");
    }
}

#[test]
fn macos_menu_bar_only_launch_has_no_window_and_no_dock_icon() {
    let mut s = tray_app(Os::MacOs, Ok(()), Settings::default());
    assert_eq!(s.boot, [Effect::CreateTray]);
    assert_eq!(s.app.update(Message::CreateTray), [hidden_dock()]);

    // About alone shows the Dock icon too.
    assert_eq!(
        pick(&mut s.app, "about"),
        [shown_dock(true), Effect::OpenWindow(WindowKind::About)]
    );
    let about = opened(&mut s.app, WindowKind::About);
    assert_eq!(
        s.app.update(Message::CloseRequested(about)),
        [hidden_dock(), Effect::CloseWindow(about)]
    );

    // Opening the window shows the Dock icon first; closing it hides it.
    assert_eq!(
        pick(&mut s.app, "open"),
        [shown_dock(true), Effect::OpenWindow(WindowKind::Main)]
    );
    let id = opened(&mut s.app, WindowKind::Main);
    assert_eq!(
        s.app.update(Message::CloseRequested(id)),
        [hidden_dock(), Effect::CloseWindow(id)]
    );
}

#[test]
fn macos_menu_bar_only_off_keeps_the_dock_icon() {
    let mut s = tray_app(Os::MacOs, Ok(()), Settings::default());
    s.app.update(Message::CreateTray);
    let _rx = with_core(&mut s.app);
    s.app.update(Message::Tray(TrayEvent::Activate));
    let id = opened(&mut s.app, WindowKind::Main);
    assert!(finds(&s.app, id, ui::MENU_BAR_ONLY));
    let mut ui = iced_test::simulator(s.app.view(id));
    ui.click(ui::MENU_BAR_ONLY).unwrap();
    for message in ui.into_messages() {
        assert_eq!(s.app.update(message), [], "already shown");
    }
    assert!(!s.app.settings().menu_bar_only);
    assert_eq!(
        s.app.update(Message::CloseRequested(id)),
        [Effect::CloseWindow(id)],
        "Dock icon stays"
    );

    // Off at launch: the window opens; the Dock icon follows on the first message.
    let mut s = tray_app(
        Os::MacOs,
        Ok(()),
        Settings {
            menu_bar_only: false,
            ..Settings::default()
        },
    );
    assert_eq!(
        s.boot,
        [Effect::CreateTray, Effect::OpenWindow(WindowKind::Main)]
    );
    assert_eq!(s.app.update(Message::CreateTray), [shown_dock(true)]);
}

#[test]
fn background_launch_never_activates_for_the_dock_icon() {
    let dir = tempfile::tempdir().unwrap();
    let (mut app, _) = App::boot(Deps {
        os: Os::MacOs,
        options: Options {
            background: true,
            ..Options::default()
        },
        ..deps(&dir)
    });
    app.update(Message::CreateTray);
    assert_eq!(
        app.update(Message::Activate),
        [shown_dock(false), Effect::OpenWindow(WindowKind::Main)]
    );
}
