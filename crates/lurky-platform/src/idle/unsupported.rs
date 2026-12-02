//! Platforms without idle detection.

use std::time::Duration;

use super::{IdleSource, SessionEvent};

const UNSUPPORTED: &str = "not supported on this platform";

pub(super) fn idle_source(_threshold: Duration) -> Result<Box<dyn IdleSource>, String> {
    Err(UNSUPPORTED.into())
}

pub(super) fn watch_session(
    _on_event: impl Fn(SessionEvent) + Send + Sync + 'static,
) -> Result<Box<dyn std::any::Any>, String> {
    Err(UNSUPPORTED.into())
}
