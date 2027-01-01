//! Platform directories for settings and data.

use std::path::{Path, PathBuf};

use crate::os::Os;

/// Reverse-DNS application id.
pub const APP_ID: &str = "com.example.lurky";
const ORG: &str = "example";
/// Command and file name.
pub const APP: &str = "lurky";

/// Directories the application reads and writes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppDirs {
    pub config_dir: PathBuf,
    pub data_dir: PathBuf,
    /// For downloaded updates; on Windows not in the roaming profile.
    pub updates_dir: PathBuf,
}

impl AppDirs {
    /// Resolves the directories for the current user from the OS base directories.
    pub fn system() -> Option<Self> {
        let base = directories::BaseDirs::new()?;
        Some(Self::from_base(
            Os::current(),
            base.config_dir(),
            base.data_dir(),
            base.data_local_dir(),
        ))
    }

    /// Builds the app directories from the OS base config and data directories
    /// (macOS `~/Library/Application Support`, Windows `%APPDATA%`,
    /// Linux `$XDG_CONFIG_HOME` / `$XDG_DATA_HOME`). `local_base` is
    /// `%LOCALAPPDATA%` on Windows and the data directory elsewhere.
    ///
    /// Matches the layout of `directories::ProjectDirs::from("com", ORG, APP)`.
    pub fn from_base(os: Os, config_base: &Path, data_base: &Path, local_base: &Path) -> Self {
        let data_in = |base: &Path| match os {
            Os::MacOs => base.join(APP_ID),
            Os::Windows => base.join(ORG).join(APP).join("data"),
            Os::Linux => base.join(APP),
        };
        Self {
            config_dir: match os {
                Os::MacOs => config_base.join(APP_ID),
                Os::Windows => config_base.join(ORG).join(APP).join("config"),
                Os::Linux => config_base.join(APP),
            },
            data_dir: data_in(data_base),
            updates_dir: data_in(local_base).join("updates"),
        }
    }

    /// Directories inside a single profile directory (`config/`, `data/`).
    pub fn in_profile(dir: &Path) -> Self {
        let data_dir = dir.join("data");
        Self {
            config_dir: dir.join("config"),
            updates_dir: data_dir.join("updates"),
            data_dir,
        }
    }

    pub fn settings_file(&self) -> PathBuf {
        self.config_dir.join("settings.toml")
    }

    pub fn log_dir(&self) -> PathBuf {
        self.data_dir.join("logs")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn macos_layout() {
        let base = Path::new("/Users/a/Library/Application Support");
        let dirs = AppDirs::from_base(Os::MacOs, base, base, base);
        assert_eq!(
            dirs.settings_file(),
            base.join(APP_ID).join("settings.toml")
        );
        assert_eq!(dirs.log_dir(), base.join(APP_ID).join("logs"));
    }

    #[test]
    fn windows_layout() {
        let base = Path::new(r"C:\Users\a\AppData\Roaming");
        let dirs = AppDirs::from_base(Os::Windows, base, base, Path::new("/local"));
        let app = base.join("example").join("lurky");
        assert_eq!(
            dirs.settings_file(),
            app.join("config").join("settings.toml")
        );
        assert_eq!(dirs.log_dir(), app.join("data").join("logs"));
        let local = Path::new("/local").join("example").join("lurky");
        assert_eq!(dirs.updates_dir, local.join("data").join("updates"));
    }

    #[test]
    fn linux_layout() {
        let dirs = AppDirs::from_base(
            Os::Linux,
            Path::new("/home/a/.config"),
            Path::new("/home/a/.local/share"),
            Path::new("/home/a/.local/share"),
        );
        assert_eq!(
            dirs.settings_file(),
            Path::new("/home/a/.config/lurky/settings.toml")
        );
        assert_eq!(dirs.log_dir(), Path::new("/home/a/.local/share/lurky/logs"));
    }

    #[test]
    fn system_matches_project_dirs() {
        let Some(dirs) = AppDirs::system() else {
            return; // no home directory in this environment
        };
        let project = directories::ProjectDirs::from("com", ORG, APP).unwrap();
        assert_eq!(dirs.config_dir, project.config_dir());
        assert_eq!(dirs.data_dir, project.data_dir());
        let local = project.data_local_dir().join("updates");
        assert_eq!(dirs.updates_dir, local);
    }
}
