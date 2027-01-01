//! Desktop notifications: `notify-rust` on macOS and Windows, the freedesktop
//! Notifications service over D-Bus on Linux.

/// A notification's text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    pub title: String,
    pub body: String,
}

/// Shows a notification; failures are logged (no notification service).
/// Blocking. `app_id` is the macOS bundle id.
pub fn show(app_id: &str, app_name: &str, notice: &Notice) {
    // Without it notify-rust looks for an app with AppleScript. Only the first
    // call counts; later ones fail.
    #[cfg(target_os = "macos")]
    if let Err(e) = notify_rust::set_application(app_id) {
        tracing::debug!(error = %e, "notification sender not set");
    }
    #[cfg(not(target_os = "macos"))]
    let _ = app_id;
    if let Err(e) = send(app_name, notice) {
        tracing::warn!(error = %e, "notification not shown");
    }
}

#[cfg(any(target_os = "macos", windows))]
fn send(app_name: &str, notice: &Notice) -> Result<(), String> {
    notify_rust::Notification::new()
        .appname(app_name)
        .summary(&notice.title)
        .body(&notice.body)
        .show()
        .map(drop)
        .map_err(|e| e.to_string())
}

#[cfg(target_os = "linux")]
fn send(app_name: &str, notice: &Notice) -> Result<(), String> {
    use std::collections::HashMap;

    let hints: HashMap<&str, zbus::zvariant::Value<'_>> = HashMap::new();
    zbus::blocking::Connection::session()
        .and_then(|session| {
            session.call_method(
                Some("org.freedesktop.Notifications"),
                "/org/freedesktop/Notifications",
                Some("org.freedesktop.Notifications"),
                "Notify",
                &(
                    app_name,
                    0u32,
                    "",
                    notice.title.as_str(),
                    notice.body.as_str(),
                    Vec::<&str>::new(),
                    hints,
                    -1i32,
                ),
            )
        })
        .map(drop)
        .map_err(|e| e.to_string())
}
