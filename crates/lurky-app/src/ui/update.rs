//! Update window: the result of a check, the offer, and the progress of an
//! update.

use std::fmt::Write as _;

use iced::widget::{button, column, container, row, space, text};
use iced::{Element, Length, Size};
use lurky_core::update::Version;
use lurky_platform::notify::Notice;

use super::about::VERSION;
use super::style::STYLE;
use crate::app::{Message, Update, WindowKind};

/// Window title.
pub const TITLE: &str = "Lurky Updates";

/// In the menus and the main window.
pub const CHECK: &str = "Check for Updates…";
pub const INSTALL: &str = "Install and restart";
pub const OPEN_PAGE: &str = "Open release page";
pub const LATER: &str = "Later";
pub const SKIP: &str = "Skip this version";
pub const CLOSE: &str = "Close";
pub const CANCEL: &str = "Cancel";
const BY_HAND: &str = "Lurky may not replace itself in its folder, so the disk image was opened. \
     Quit Lurky, then drag the new version onto Applications.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Msg {
    Install,
    OpenPage,
    Skip,
}

/// What the window shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Checking,
    UpToDate,
    /// The package was upgraded while the app runs.
    Replaced,
    Unavailable,
    CheckFailed(String),
    Offer(Update),
    /// With the percentage.
    Downloading(Update, u8),
    Installing(Version),
    OpenedImage,
    Failed(String),
}

impl Phase {
    /// An update is under way.
    pub fn is_busy(&self) -> bool {
        matches!(self, Self::Downloading(..) | Self::Installing(_))
    }
}

fn available(version: Version) -> String {
    format!("Lurky {version} is available")
}

/// The notification for a newer version. `in_menu`: the tray menu offers it.
pub fn notice(version: Version, in_menu: bool) -> Notice {
    let mut body = format!("You have {VERSION}.");
    if in_menu {
        let _ = write!(body, " Choose “Update to {version}…” in the Lurky menu.");
    }
    Notice {
        title: available(version),
        body,
    }
}

/// The notification when the installer or the new version did not start.
pub fn not_started() -> Notice {
    Notice {
        title: "The update was not finished".to_owned(),
        body: "Start Lurky again by hand. The log has the details.".to_owned(),
    }
}

/// Room for the title, two lines of text that wrap once and the buttons.
pub const SIZE: Size = Size::new(440.0, 190.0);

pub fn window(phase: &Phase) -> Element<'_, Message> {
    let action = |label, message| button(text(label).size(STYLE.text_size)).on_press(message);
    let act = |label, msg| action(label, Message::Update(msg));
    let leave = |label| action(label, Message::CloseWindow(WindowKind::Update));
    let close = || vec![leave(CLOSE)];
    let (heading, lines, buttons) = match phase {
        Phase::Checking => ("Checking for updates…".to_owned(), vec![], close()),
        Phase::UpToDate => (
            "Lurky is up to date".to_owned(),
            vec![format!("{VERSION} is the newest version.")],
            close(),
        ),
        Phase::Replaced => (
            "A new version is installed".to_owned(),
            vec!["Quit Lurky and start it again to use it.".to_owned()],
            close(),
        ),
        Phase::CheckFailed(error) => (
            "Checking for updates failed".to_owned(),
            vec![error.clone()],
            close(),
        ),
        Phase::Unavailable => (
            "Updates are not available".to_owned(),
            vec![
                "This copy was not installed by Lurky's installer, or was built without updates."
                    .to_owned(),
            ],
            close(),
        ),
        Phase::Offer(update) => {
            let version = update.offer.version;
            let mut lines = vec![format!("You have {VERSION}.")];
            let install = if update.kind.is_package() {
                lines.push("Download the new package from the release page.".to_owned());
                act(OPEN_PAGE, Msg::OpenPage)
            } else {
                act(INSTALL, Msg::Install)
            };
            (
                available(version),
                lines,
                vec![act(SKIP, Msg::Skip), leave(LATER), install],
            )
        }
        Phase::Downloading(update, percent) => (
            format!("Downloading Lurky {}", update.offer.version),
            vec![format!("{percent}%")],
            vec![leave(CANCEL)],
        ),
        Phase::Installing(version) => (
            format!("Installing Lurky {version}"),
            vec!["Lurky restarts in a moment.".to_owned()],
            vec![],
        ),
        Phase::OpenedImage => (
            "Finish the update by hand".to_owned(),
            vec![BY_HAND.to_owned()],
            close(),
        ),
        Phase::Failed(error) => ("The update failed".to_owned(), vec![error.clone()], close()),
    };
    let lines = lines.into_iter().fold(column![].spacing(2), |col, line| {
        col.push(text(line).size(STYLE.small_text_size))
    });
    let buttons = buttons.into_iter().fold(
        row![space::horizontal()].spacing(STYLE.spacing),
        iced::widget::Row::push,
    );
    column![
        text(heading).size(STYLE.title_size),
        container(lines).height(Length::Fill),
        buttons,
    ]
    .spacing(STYLE.spacing)
    .padding(STYLE.padding)
    .into()
}

#[cfg(test)]
mod tests {
    use iced_test::Simulator;
    use lurky_core::update::{Artifact, Offer, fetch};
    use lurky_platform::update::InstallKind;

    use super::*;

    #[test]
    fn every_phase_fits_the_window() {
        let version: Version = "10.10.10-rc10".parse().unwrap();
        let update = |kind| Update {
            offer: Offer {
                version,
                notes_url: String::new(),
                artifact: Artifact {
                    url: String::new(),
                    size: 1,
                    signature: String::new(),
                },
            },
            kind,
        };
        let no_server = "The update server could not be reached";
        let you_have = format!("You have {VERSION}.");
        // The last line of text and the buttons.
        for (phase, line, buttons) in [
            (Phase::Checking, "Checking for updates…", &[CLOSE][..]),
            (Phase::UpToDate, "Lurky is up to date", &[CLOSE]),
            (Phase::Unavailable, "Updates are not available", &[CLOSE]),
            (
                Phase::Replaced,
                "Quit Lurky and start it again to use it.",
                &[CLOSE],
            ),
            (Phase::CheckFailed(no_server.into()), no_server, &[CLOSE]),
            (
                Phase::Offer(update(InstallKind::Msi)),
                &you_have,
                &[SKIP, LATER, INSTALL],
            ),
            (
                Phase::Offer(update(InstallKind::Deb)),
                "Download the new package from the release page.",
                &[SKIP, LATER, OPEN_PAGE],
            ),
            (
                Phase::Downloading(update(InstallKind::Msi), 100),
                "100%",
                &[CANCEL],
            ),
            (
                Phase::Installing(version),
                "Lurky restarts in a moment.",
                &[],
            ),
            (Phase::OpenedImage, BY_HAND, &[CLOSE]),
            (
                Phase::Failed(fetch::UNVERIFIED.into()),
                fetch::UNVERIFIED,
                &[CLOSE],
            ),
        ] {
            let mut ui = Simulator::with_size(iced::Settings::default(), SIZE, window(&phase));
            let line = ui.find(line).unwrap().bounds();
            let mut left = STYLE.padding;
            let mut top = SIZE.height - STYLE.padding;
            for label in buttons {
                let b = ui.find(*label).unwrap().bounds();
                assert!(b.x >= left, "{phase:?}: {label} at {b:?}");
                assert!(b.height < 2.0 * STYLE.text_size, "{phase:?}: {label} wraps");
                left = b.x + b.width;
                top = top.min(b.y);
            }
            assert!(left <= SIZE.width - STYLE.padding, "{phase:?}: {left}");
            assert!(line.y + line.height <= top, "{phase:?}: {line:?}, {top}");
        }
    }
}
