//! Domain model, settings and the core worker. No UI or platform dependencies.

pub mod dirs;
pub mod launch;
pub mod os;
pub mod settings;
#[cfg(any(test, feature = "test-support"))]
pub mod test_env;
pub mod update;
pub mod worker;
