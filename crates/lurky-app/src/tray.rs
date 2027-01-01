//! Tray / menu bar menu: built from app state, actions parsed back from item ids.

use lurky_core::update::Version;
use lurky_platform::tray::{MenuItem, TrayMenu, Unavailable};

use crate::ui;

/// What a tray menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    OpenWindow,
    /// The About window.
    About,
    /// Check for updates, or show the one that was found.
    Update,
    Quit,
}

/// The menu item for updates.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateItem {
    /// This app does not update itself.
    Hidden,
    Check,
    /// This version was found.
    Install(Version),
}

const SUMMARY: &str = "summary";
const OPEN: &str = "open";
const ABOUT: &str = "about";
const UPDATE: &str = "update";
const QUIT: &str = "quit";

impl MenuAction {
    pub fn parse(id: &str) -> Option<Self> {
        Some(match id {
            OPEN => Self::OpenWindow,
            ABOUT => Self::About,
            UPDATE => Self::Update,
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

fn update_item(update: UpdateItem) -> MenuItem {
    match update {
        UpdateItem::Hidden => MenuItem::action(UPDATE, ui::update::CHECK, false).hidden(),
        UpdateItem::Check => MenuItem::action(UPDATE, ui::update::CHECK, true),
        UpdateItem::Install(v) => MenuItem::action(UPDATE, format!("Update to {v}…"), true),
    }
}

/// The tray menu: Open Lurky and the summary, then About Lurky, the update
/// item, Quit.
pub fn menu(save_failed: bool, update: UpdateItem) -> TrayMenu {
    TrayMenu {
        items: vec![
            MenuItem::action(OPEN, "Open Lurky", true),
            MenuItem::action(SUMMARY, summary(save_failed), false),
            MenuItem::separator(),
            MenuItem::action(ABOUT, ui::about::TITLE, true),
            update_item(update),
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

    /// Without an update item.
    fn menu(save_failed: bool) -> TrayMenu {
        super::menu(save_failed, UpdateItem::Hidden)
    }

    fn summary_label(menu: &TrayMenu) -> &str {
        &menu.items.iter().find(|i| i.id == SUMMARY).unwrap().label
    }

    fn labels(menu: &TrayMenu) -> Vec<(&str, bool)> {
        menu.items
            .iter()
            .filter(|i| i.kind != ItemKind::Separator && i.visible)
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
    fn update_item_after_about() {
        for (update, label) in [
            (UpdateItem::Check, "Check for Updates…"),
            (
                UpdateItem::Install("0.3.1".parse().unwrap()),
                "Update to 0.3.1…",
            ),
        ] {
            let menu = super::menu(false, update);
            assert_eq!(
                labels(&menu)[2..],
                [("About Lurky", true), (label, true), ("Quit", true)]
            );
            let item = menu.items.iter().find(|i| i.label == label).unwrap();
            assert_eq!(MenuAction::parse(&item.id), Some(MenuAction::Update));
        }
    }

    #[test]
    fn dock_icon_follows_menu_bar_only_and_windows() {
        assert!(!dock_icon_visible(true, false));
        assert!(dock_icon_visible(true, true));
        assert!(dock_icon_visible(false, false));
        assert!(dock_icon_visible(false, true));
    }
}
