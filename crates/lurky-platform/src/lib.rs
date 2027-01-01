//! OS integrations behind small, testable interfaces.

pub mod autostart;
pub mod idle;
#[cfg(target_os = "macos")]
pub mod macos;
pub mod notify;
pub mod single_instance;
pub mod tray;
pub mod update;
#[cfg(windows)]
pub mod windows;
