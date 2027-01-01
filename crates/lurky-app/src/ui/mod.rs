//! Views.

pub mod about;
pub mod style;
pub mod update;

use iced::widget::{button, checkbox, column, container, pick_list, row, space, text};
use iced::{Element, Length};
use lurky_core::settings::{Settings, ThemePreference};

use crate::app::Message;
use style::STYLE;

/// Full app name: main window title, About window.
pub const APP_NAME: &str = "Lurky - Sample App";
/// Short name where space is tight.
pub const SHORT_NAME: &str = "lurky";

pub struct MainView<'a> {
    pub settings: &'a Settings,
    pub start_at_login_error: Option<&'a str>,
    pub save_error: Option<&'a str>,
    /// macOS: offer "Menu bar only".
    pub menu_bar_only_setting: bool,
    /// The app updates itself.
    pub updates: bool,
    /// No tray icon: why, and how to get one. About and Quit then show in
    /// the window, as there is no tray menu to offer them.
    pub tray_hint: Option<String>,
}

pub const MENU_BAR_ONLY: &str = "Menu bar only (no Dock icon while the window is closed)";

pub const AUTO_UPDATE_CHECK: &str = "Check for updates automatically";

pub fn main_window<'a>(view: &MainView<'a>) -> Element<'a, Message> {
    let mut settings = column![
        checkbox(view.settings.start_at_login)
            .label("Start at login")
            .on_toggle(Message::StartAtLoginToggled)
            .text_size(STYLE.text_size),
        row![
            text("Theme").size(STYLE.text_size),
            pick_list(
                ThemePreference::ALL,
                Some(view.settings.theme),
                Message::ThemeChanged
            )
            .text_size(STYLE.text_size),
        ]
        .spacing(STYLE.spacing)
        .align_y(iced::Alignment::Center),
    ]
    .spacing(STYLE.spacing / 2.0);
    if view.menu_bar_only_setting {
        settings = settings.push(
            checkbox(view.settings.menu_bar_only)
                .label(MENU_BAR_ONLY)
                .on_toggle(Message::MenuBarOnlyToggled)
                .text_size(STYLE.text_size),
        );
    }
    if view.updates {
        settings = settings.push(
            row![
                checkbox(view.settings.auto_update_check)
                    .label(AUTO_UPDATE_CHECK)
                    .on_toggle(Message::AutoUpdateCheckToggled)
                    .text_size(STYLE.text_size),
                button(text(update::CHECK).size(STYLE.small_text_size))
                    .on_press(Message::CheckForUpdates),
            ]
            .spacing(STYLE.spacing)
            .align_y(iced::Alignment::Center)
            // Narrow windows.
            .wrap(),
        );
    }
    if let Some(hint) = &view.tray_hint {
        settings = settings.push(text(hint.clone()).size(STYLE.small_text_size));
    }
    if let Some(error) = view.save_error {
        settings = settings
            .push(text(format!("Could not save settings: {error}")).size(STYLE.small_text_size));
    }
    if let Some(error) = view.start_at_login_error {
        settings = settings.push(
            text(format!("Could not update login items: {error}")).size(STYLE.small_text_size),
        );
    }

    let mut content = column![
        text(APP_NAME).size(STYLE.title_size),
        // Empty content area; put your own views here.
        container(space()).width(Length::Fill).height(Length::Fill),
        settings,
    ]
    .spacing(STYLE.spacing)
    .padding(STYLE.padding);
    if view.tray_hint.is_some() {
        content = content.push(
            row![
                space::horizontal(),
                button(text("About").size(STYLE.text_size))
                    .on_press(Message::ShowWindow(crate::app::WindowKind::About)),
                button(text("Quit").size(STYLE.text_size)).on_press(Message::Quit),
            ]
            .spacing(STYLE.spacing),
        );
    }

    content.into()
}

#[cfg(test)]
mod tests {
    use iced_test::Simulator;
    use lurky_platform::tray::Unavailable;

    use super::*;

    #[test]
    fn main_window_fits_without_a_tray() {
        for size in [iced::Size::new(360.0, 280.0), iced::Size::new(480.0, 360.0)] {
            let view = MainView {
                settings: &Settings::default(),
                start_at_login_error: None,
                save_error: None,
                menu_bar_only_setting: false,
                updates: true,
                tray_hint: Some(crate::tray::no_tray_hint(&Unavailable::NoHost(
                    String::new(),
                ))),
            };
            let mut ui = Simulator::with_size(iced::Settings::default(), size, main_window(&view));
            for label in [AUTO_UPDATE_CHECK, update::CHECK, "Quit"] {
                let b = ui.find(label).unwrap().bounds();
                assert!(b.x + b.width <= size.width, "{label} at {b:?}");
                assert!(b.y + b.height <= size.height, "{label} at {b:?}");
            }
        }
    }
}
