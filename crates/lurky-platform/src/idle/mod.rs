//! Input idle time and sleep / screen-lock events; see `docs/idle-detection.md`.
//!
//! Raw OS values go through pure mappers in the per-platform files, which are
//! unit-tested.

use std::sync::{Arc, Mutex};
use std::time::Duration;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
mod unsupported;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
use linux as sys;
#[cfg(target_os = "macos")]
use macos as sys;
#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
use unsupported as sys;
#[cfg(windows)]
use windows as sys;

/// Sleep, wake, screen lock and unlock.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionEvent {
    Sleep,
    Wake,
    Lock,
    Unlock,
}

/// Time since the last keyboard or pointer input.
pub trait IdleSource: Send {
    fn idle_time(&mut self) -> Result<Duration, String>;
    /// Which OS interface this is (logs, settings).
    fn name(&self) -> &'static str;
}

/// The platform's idle source, or why there is none. `threshold` is the
/// idle threshold; event-based sources (Wayland) need it up front.
pub fn idle_source(threshold: Duration) -> Result<Box<dyn IdleSource>, String> {
    sys::idle_source(threshold)
}

/// Keeps session events coming. Dropping it stops them on macOS and Windows;
/// on Linux they stop with the process.
pub struct SessionWatch {
    _inner: Box<dyn std::any::Any>,
}

/// Calls `on_event` for sleep, wake, lock and unlock. macOS: call on the main
/// thread (events arrive on it).
pub fn watch_session(
    on_event: impl Fn(SessionEvent) + Send + Sync + 'static,
) -> Result<SessionWatch, String> {
    sys::watch_session(on_event).map(|inner| SessionWatch { _inner: inner })
}

/// An [`IdleSource`] for tests: reports whatever was last [`set`](Self::set),
/// through any clone.
#[derive(Clone, Default)]
pub struct FakeIdle {
    name: &'static str,
    idle: Arc<Mutex<Duration>>,
}

impl FakeIdle {
    pub fn named(name: &'static str) -> Self {
        Self {
            name,
            ..Self::default()
        }
    }

    pub fn set(&self, idle: Duration) {
        *self.idle.lock().unwrap() = idle;
    }
}

impl IdleSource for FakeIdle {
    fn idle_time(&mut self) -> Result<Duration, String> {
        Ok(*self.idle.lock().unwrap())
    }

    fn name(&self) -> &'static str {
        self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_reports_the_last_set_idle_time() {
        let fake = FakeIdle::named("fake");
        let mut source: Box<dyn IdleSource> = Box::new(fake.clone());
        assert_eq!(source.idle_time(), Ok(Duration::ZERO));
        fake.set(Duration::from_secs(90));
        assert_eq!(source.idle_time(), Ok(Duration::from_secs(90)));
        assert_eq!(source.name(), "fake");
    }
}
