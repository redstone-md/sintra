//! Picks the engine `[browser] engine` names.

use crate::domain::error::BrowserError;
use crate::domain::policy::NavigationPolicy;
use crate::domain::ports::BrowserSession;
use crate::domain::settings::BrowserSettings;
use crate::infrastructure::chrome::{self, ChromeSession};
use crate::infrastructure::firefox::{self, FirefoxSession};
use sintra_config::{BrowserConfig, BrowserEngine};

/// Starts the configured browser; every tab it opens passes `policy`.
pub async fn launch(
    settings: &BrowserSettings,
    policy: NavigationPolicy,
) -> Result<Box<dyn BrowserSession>, BrowserError> {
    Ok(match settings.config.engine {
        BrowserEngine::Chrome => Box::new(ChromeSession::start(settings, policy).await?),
        BrowserEngine::Firefox => Box::new(FirefoxSession::start(settings, policy).await?),
    })
}

/// Whether the configured engine's browser, and for Firefox geckodriver,
/// is found on this machine.
pub fn browser_installed(config: &BrowserConfig) -> bool {
    match config.engine {
        BrowserEngine::Chrome => match &config.executable {
            Some(path) => path.is_file(),
            None => chrome::installed(),
        },
        BrowserEngine::Firefox => firefox::installed(config.executable.as_ref()),
    }
}
