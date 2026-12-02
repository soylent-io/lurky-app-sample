//! Tray (macOS menu bar) icon with an Open/Quit menu.
//!
//! Install it once, on the main thread, after the event loop exists (e.g. from
//! iced's boot): macOS and Windows deliver its events through that loop. On
//! Linux the KSNI backend talks D-Bus on its own thread; without a
//! `StatusNotifier` host (e.g. stock GNOME) no icon is shown.

use std::cell::RefCell;
use std::io;
use std::sync::Arc;

use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

/// User actions from the tray icon and its menu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrayEvent {
    /// Show the main window.
    Activate,
    Quit,
}

/// What the tray shows.
pub struct Contents<'a> {
    pub tooltip: &'a str,
    pub open_label: &'a str,
    pub quit_label: &'a str,
    /// RGBA, [`ICON_SIZE`] pixels square. macOS uses only the alpha channel
    /// and tints it to match the menu bar.
    pub icon_rgba: Vec<u8>,
}

/// Icon edge in pixels: macOS draws it at 18 pt on 2x displays.
pub const ICON_SIZE: u32 = if cfg!(target_os = "macos") { 36 } else { 32 };
const ICON_SCALE: f64 = if cfg!(target_os = "macos") { 2.0 } else { 1.0 };

const OPEN_ID: &str = "open";
const QUIT_ID: &str = "quit";

/// macOS opens the menu on left click; elsewhere left click opens the window.
const MENU_ON_LEFT_CLICK: bool = cfg!(target_os = "macos");

thread_local! {
    /// The icon disappears when dropped; see [`RemoveOnDrop`].
    static TRAY: RefCell<Option<TrayIcon>> = const { RefCell::new(None) };
}

/// Removes the tray icon when dropped. Create it on the thread that calls
/// [`install`] and keep it for the event loop's lifetime: thread-locals are not
/// dropped at process exit, and Windows would leave a stale icon behind.
pub struct RemoveOnDrop;

impl Drop for RemoveOnDrop {
    fn drop(&mut self) {
        TRAY.with_borrow_mut(Option::take);
    }
}

/// Shows the tray icon and sends its events to `handler` (from any thread).
/// Call once: tray-icon keeps the first click handler.
pub fn install(
    contents: Contents<'_>,
    handler: impl Fn(TrayEvent) + Send + Sync + 'static,
) -> io::Result<()> {
    let menu = Menu::with_items(&[
        &MenuItem::with_id(OPEN_ID, contents.open_label, true, None),
        &PredefinedMenuItem::separator(),
        &MenuItem::with_id(QUIT_ID, contents.quit_label, true, None),
    ])
    .map_err(io::Error::other)?;
    let icon = Icon::from_rgba_with_scale(contents.icon_rgba, ICON_SIZE, ICON_SIZE, ICON_SCALE)
        .map_err(io::Error::other)?;

    let handler = Arc::new(handler);
    let on_menu = Arc::clone(&handler);
    MenuEvent::set_event_handler(Some(Arc::new(move |event: MenuEvent| {
        if let Some(event) = menu_event(event.id.as_ref()) {
            on_menu(event);
        }
    })));
    TrayIconEvent::set_event_handler(Some(move |event| {
        if let TrayIconEvent::Click {
            button,
            button_state,
            ..
        } = event
            && opens_window(button, button_state)
        {
            handler(TrayEvent::Activate);
        }
    }));

    let builder = TrayIconBuilder::new()
        .with_tooltip(contents.tooltip)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(MENU_ON_LEFT_CLICK);
    #[cfg(target_os = "macos")]
    let builder = builder.with_icon_templated(icon);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.with_icon(icon);
    let tray = builder.build().map_err(io::Error::other)?;
    TRAY.with_borrow_mut(|slot| *slot = Some(tray));
    Ok(())
}

fn menu_event(id: &str) -> Option<TrayEvent> {
    match id {
        OPEN_ID => Some(TrayEvent::Activate),
        QUIT_ID => Some(TrayEvent::Quit),
        _ => None,
    }
}

fn opens_window(button: MouseButton, state: MouseButtonState) -> bool {
    !MENU_ON_LEFT_CLICK && button == MouseButton::Left && state == MouseButtonState::Up
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_map_to_events() {
        assert_eq!(menu_event(OPEN_ID), Some(TrayEvent::Activate));
        assert_eq!(menu_event(QUIT_ID), Some(TrayEvent::Quit));
        assert_eq!(menu_event("other"), None);
    }

    #[test]
    fn left_click_release_opens_window_where_menu_is_on_right_click() {
        assert_eq!(
            opens_window(MouseButton::Left, MouseButtonState::Up),
            !MENU_ON_LEFT_CLICK
        );
        assert!(!opens_window(MouseButton::Left, MouseButtonState::Down));
        assert!(!opens_window(MouseButton::Right, MouseButtonState::Up));
    }
}
