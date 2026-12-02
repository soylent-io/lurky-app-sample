//! Tray status: icon, title and tooltip, derived purely from app state.
//!
//! A sample: the icon shows an error badge while the settings could not be
//! saved. Add states (and icons via `scripts/render-tray-icons`) as the app
//! grows; set `title` to show text next to the icon (macOS, Linux labels).

use lurky_core::os::Os;
use lurky_platform::tray::Status;
use lurky_platform::tray::icons::Asset;

use crate::{tray, ui};

macro_rules! icon {
    ($name:literal) => {
        include_bytes!(concat!("../../../packaging/icons/tray/", $name, ".png"))
    };
}

// `static`: one address per file, which `Asset` equality relies on.
/// `[plain, with error badge]`.
static TEMPLATE_ICONS: [&[u8]; 2] = [icon!("template-ready"), icon!("template-ready-error")];
static COLOR_ICONS: [&[u8]; 2] = [icon!("color-ready"), icon!("color-ready-error")];

/// macOS: black template glyphs the system tints for light and dark menu
/// bars (36 px, drawn at 18 pt). Windows and Linux: colored icons.
pub fn icon(os: Os, error: bool) -> Asset {
    let (table, template) = match os {
        Os::MacOs => (&TEMPLATE_ICONS, true),
        Os::Windows | Os::Linux => (&COLOR_ICONS, false),
    };
    Asset {
        png: table[usize::from(error)],
        template,
    }
}

/// The status for the current state.
pub fn derive(os: Os, save_failed: bool) -> Status {
    Status {
        icon: icon(os, save_failed),
        title: None,
        tooltip: format!("{} — {}", ui::APP_NAME, tray::summary(save_failed)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_per_os_and_badge() {
        let mac = icon(Os::MacOs, false);
        assert!(mac.template);
        assert!(!icon(Os::Windows, false).template);
        assert_eq!(icon(Os::Linux, false), icon(Os::Windows, false));
        assert_ne!(mac, icon(Os::MacOs, true));
        for os in [Os::MacOs, Os::Windows, Os::Linux] {
            for error in [false, true] {
                icon(os, error).decode().unwrap();
            }
        }
    }

    #[test]
    fn tooltip_names_the_state() {
        assert_eq!(
            derive(Os::Linux, false).tooltip,
            "Lurky - Sample App — Ready"
        );
        let failed = derive(Os::Linux, true);
        assert_eq!(failed.tooltip, "Lurky - Sample App — Settings not saved");
        assert_eq!(failed.icon, icon(Os::Linux, true));
        assert_eq!(failed.title, None);
    }
}
