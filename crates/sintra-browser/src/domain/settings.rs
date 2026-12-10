//! `[browser]` with the profile directory resolved.

use sintra_config::BrowserConfig;
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Profile directory beside the configuration when none is set.
const DEFAULT_PROFILE: &str = "browser-profile";

/// The browser's settings as configured at start.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrowserSettings {
    /// The `[browser]` section.
    pub config: BrowserConfig,
    /// Where cookies, sign-ins and site data are kept.
    pub profile_dir: PathBuf,
}

impl BrowserSettings {
    /// Settings with `profile_dir` resolved against `config_dir`, the
    /// directory of `sintra.toml`.
    pub fn new(config: BrowserConfig, config_dir: &Path) -> Self {
        let profile_dir = match &config.profile_dir {
            Some(dir) if dir.is_absolute() => dir.clone(),
            Some(dir) => config_dir.join(dir),
            None => config_dir.join(DEFAULT_PROFILE),
        };
        Self {
            config,
            profile_dir,
        }
    }

    /// How long a tab may sit unused.
    pub fn idle_close(&self) -> Duration {
        Duration::from_secs(self.config.idle_close_minutes * 60)
    }
}
