//! Views.

pub mod about;
pub mod style;

use iced::widget::{
    button, center, checkbox, column, container, opaque, pick_list, row, space, stack, text,
};
use iced::{Element, Length};
use lurky_core::settings::{Settings, ThemePreference};

use crate::app::Message;
use style::STYLE;

/// Full app name: window title, About dialog.
pub const APP_NAME: &str = "Lurky - Sample App";
/// Short name where space is tight.
pub const SHORT_NAME: &str = "lurky";

pub struct MainView<'a> {
    pub settings: &'a Settings,
    pub start_at_login_error: Option<&'a str>,
    pub save_error: Option<&'a str>,
    pub show_about: bool,
    /// macOS: offer "Menu bar only".
    pub menu_bar_only_setting: bool,
    /// No tray icon: why, and how to get one. About and Quit then show in
    /// the window, as there is no tray menu to offer them.
    pub tray_hint: Option<String>,
}

pub const MENU_BAR_ONLY: &str = "Menu bar only (no Dock icon while the window is closed)";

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
                button(text("About").size(STYLE.text_size)).on_press(Message::ShowAbout(true)),
                button(text("Quit").size(STYLE.text_size)).on_press(Message::Quit),
            ]
            .spacing(STYLE.spacing),
        );
    }

    if view.show_about {
        modal(content, about::dialog())
    } else {
        content.into()
    }
}

/// `dialog` centered over `content`, which cannot be used meanwhile.
fn modal<'a>(
    content: impl Into<Element<'a, Message>>,
    dialog: Element<'a, Message>,
) -> Element<'a, Message> {
    stack![
        content.into(),
        opaque(center(dialog).padding(STYLE.padding))
    ]
    .into()
}
