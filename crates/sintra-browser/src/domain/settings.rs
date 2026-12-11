//! `[browser]` with the profile directory resolved.

use sintra_config::{BrowserConfig, BrowserEngine};
use std::path::{Path, PathBuf};
use std::time::Duration;

/// Window and viewport size in CSS pixels; large enough for most boards.
pub const VIEWPORT: (u32, u32) = (1280, 800);
/// Profile directory beside the configuration when none is set. Each
/// engine keeps its own: their profiles do not mix.
fn default_profile(engine: BrowserEngine) -> &'static str {
    match engine {
        BrowserEngine::Chrome => "browser-profile",
        BrowserEngine::Firefox => "browser-profile-firefox",
    }
}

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
            None => config_dir.join(default_profile(config.engine)),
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
