//! Launch options read from the environment (development and tests only).

use std::path::PathBuf;

/// Keeps all app state (settings, logs, single-instance socket) under this
/// directory and leaves OS login items alone. Used by tests and `cargo xtask`.
pub const PROFILE_DIR_ENV: &str = "LURKY_PROFILE_DIR";
/// `1` opens the main window without taking focus (macOS only).
pub const BACKGROUND_ENV: &str = "LURKY_BACKGROUND";
/// Address of another update manifest; also takes pre-releases.
pub const UPDATE_URL_ENV: &str = "LURKY_UPDATE_URL";

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LaunchOptions {
    pub profile_dir: Option<PathBuf>,
    pub background: bool,
    pub update_url: Option<String>,
}

impl LaunchOptions {
    pub fn from_env() -> Self {
        Self::from_vars(|name| std::env::var_os(name).and_then(|v| v.into_string().ok()))
    }

    /// Builds the options from a variable lookup.
    pub fn from_vars(var: impl Fn(&str) -> Option<String>) -> Self {
        Self {
            profile_dir: var(PROFILE_DIR_ENV)
                .filter(|v| !v.is_empty())
                .map(PathBuf::from),
            background: var(BACKGROUND_ENV).is_some_and(|v| v == "1"),
            update_url: var(UPDATE_URL_ENV).filter(|v| !v.is_empty()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(vars: &[(&str, &str)]) -> LaunchOptions {
        LaunchOptions::from_vars(|name| {
            vars.iter()
                .find(|(k, _)| *k == name)
                .map(|(_, v)| (*v).to_owned())
        })
    }

    #[test]
    fn defaults_without_vars() {
        assert_eq!(options(&[]), LaunchOptions::default());
    }

    #[test]
    fn background_only_for_one() {
        assert!(options(&[(BACKGROUND_ENV, "1")]).background);
        assert!(!options(&[(BACKGROUND_ENV, "0")]).background);
        assert!(!options(&[(BACKGROUND_ENV, "")]).background);
    }

    #[test]
    fn update_url_ignores_empty() {
        let url = |v| options(&[(UPDATE_URL_ENV, v)]).update_url;
        assert_eq!(
            url("http://x/latest.json").as_deref(),
            Some("http://x/latest.json")
        );
        assert_eq!(url(""), None);
    }

    #[test]
    fn profile_dir_ignores_empty() {
        assert_eq!(
            options(&[(PROFILE_DIR_ENV, "/tmp/p")]).profile_dir,
            Some(PathBuf::from("/tmp/p"))
        );
        assert_eq!(options(&[(PROFILE_DIR_ENV, "")]).profile_dir, None);
    }
}
