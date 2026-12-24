//! Tray / menu bar menu: built from app state, actions parsed back from item ids.

use lurky_platform::tray::{MenuItem, TrayMenu, Unavailable};

/// What a tray menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    OpenWindow,
    /// The About window.
    About,
    Quit,
}

const SUMMARY: &str = "summary";
const OPEN: &str = "open";
const ABOUT: &str = "about";
const QUIT: &str = "quit";

impl MenuAction {
    pub fn parse(id: &str) -> Option<Self> {
        Some(match id {
            OPEN => Self::OpenWindow,
            ABOUT => Self::About,
            QUIT => Self::Quit,
            _ => return None,
        })
    }
}

pub const READY: &str = "Ready";
pub const SAVE_FAILED: &str = "Settings not saved";

/// Menu summary line and tooltip text: what the app is doing.
pub fn summary(save_failed: bool) -> &'static str {
    if save_failed { SAVE_FAILED } else { READY }
}

/// The tray menu: Open Lurky and the summary, then About Lurky, Quit.
pub fn menu(save_failed: bool) -> TrayMenu {
    TrayMenu {
        items: vec![
            MenuItem::action(OPEN, "Open Lurky", true),
            MenuItem::action(SUMMARY, summary(save_failed), false),
            MenuItem::separator(),
            MenuItem::action(ABOUT, crate::ui::about::TITLE, true),
            MenuItem::separator(),
            MenuItem::action(QUIT, "Quit", true),
        ],
    }
}

/// macOS activation policy: a Dock icon unless "Menu bar only" is on and no
/// window is open.
pub fn dock_icon_visible(menu_bar_only: bool, any_window: bool) -> bool {
    !menu_bar_only || any_window
}

/// Settings hint when Linux has no tray host.
pub const NO_TRAY_HINT: &str = "No system tray found, so Lurky runs as a normal window and quits when it is closed. \
     KDE Plasma shows the tray icon; on GNOME, install the \"AppIndicator and KStatusNotifierItem Support\" extension and restart Lurky.";

/// Settings hint when there is no tray icon.
pub fn no_tray_hint(reason: &Unavailable) -> String {
    match reason {
        Unavailable::NoHost(_) => NO_TRAY_HINT.to_owned(),
        Unavailable::Failed(e) => {
            format!(
                "The tray icon could not be shown ({e}), so Lurky quits when its window is closed."
            )
        }
    }
}

#[cfg(test)]
mod tests {
    use lurky_platform::tray::ItemKind;

    use super::*;

    fn summary_label(menu: &TrayMenu) -> &str {
        &menu.items.iter().find(|i| i.id == SUMMARY).unwrap().label
    }

    fn labels(menu: &TrayMenu) -> Vec<(&str, bool)> {
        menu.items
            .iter()
            .filter(|i| i.kind != ItemKind::Separator)
            .map(|i| (i.label.as_str(), i.enabled))
            .collect()
    }

    #[test]
    fn menu_order_and_flags() {
        assert_eq!(
            labels(&menu(false)),
            [
                ("Open Lurky", true),
                ("Ready", false),
                ("About Lurky", true),
                ("Quit", true),
            ]
        );
        assert_eq!(summary_label(&menu(true)), SAVE_FAILED);
        // Open Lurky and the summary form the first section.
        assert_eq!(menu(false).items[2].kind, ItemKind::Separator);
    }

    #[test]
    fn item_ids_round_trip() {
        let actions: Vec<_> = menu(false)
            .items
            .iter()
            .filter(|i| i.enabled)
            .map(|i| MenuAction::parse(&i.id))
            .collect();
        assert_eq!(
            actions,
            [
                Some(MenuAction::OpenWindow),
                Some(MenuAction::About),
                Some(MenuAction::Quit),
            ]
        );
        assert_eq!(MenuAction::parse(SUMMARY), None);
        assert_eq!(MenuAction::parse(""), None);
    }

    #[test]
    fn dock_icon_follows_menu_bar_only_and_windows() {
        assert!(!dock_icon_visible(true, false));
        assert!(dock_icon_visible(true, true));
        assert!(dock_icon_visible(false, false));
        assert!(dock_icon_visible(false, true));
    }
}
