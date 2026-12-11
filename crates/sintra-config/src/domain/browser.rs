//! The built-in browser: a real Chrome, Chromium or Firefox, with a profile
//! that keeps cookies and sign-ins between runs.

use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;
use std::path::PathBuf;

/// Which browser Sintra drives.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BrowserEngine {
    /// Chrome or Chromium over the DevTools protocol.
    #[default]
    Chrome,
    /// Firefox over WebDriver BiDi through geckodriver.
    Firefox,
}

impl BrowserEngine {
    /// The name in `sintra.toml`.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Chrome => "chrome",
            Self::Firefox => "firefox",
        }
    }
}

/// The `[browser]` section. File-only apart from `engine`, which the
/// dashboard may change; it applies at start.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct BrowserConfig {
    /// Offer the `browser.*` tools and the dashboard's live view.
    pub enabled: bool,
    /// The browser to drive.
    pub engine: BrowserEngine,
    /// The browser to launch (Chrome or Chromium, or Firefox); found on
    /// `PATH` and in the usual install paths when unset.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub executable: Option<PathBuf>,
    /// DevTools address of a Chrome that is already running, such as
    /// `http://127.0.0.1:9222`; Sintra then attaches instead of launching.
    /// Chrome only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cdp_url: Option<String>,
    /// Run without a window. A headed browser needs a display (`display`,
    /// e.g. Xvfb on a server).
    pub headless: bool,
    /// X display for a headed browser, such as `:99`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub display: Option<String>,
    /// The browser's own sandbox. Turn off only when Sintra runs as root,
    /// which Chrome refuses with the sandbox on, or where Firefox's content
    /// sandbox cannot start, as in some containers.
    pub sandbox: bool,
    /// The browser profile; `browser-profile` beside the configuration
    /// when unset. Created with mode 0700.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile_dir: Option<PathBuf>,
    /// Open tabs at once, across all conversations.
    pub max_tabs: usize,
    /// A tab nobody used for this long is closed; the browser quits once
    /// no tab is left.
    pub idle_close_minutes: u64,
    /// Hosts the browser may open even though they are private or local,
    /// such as `127.0.0.1` or `game.lan`. A name also covers its subdomains.
    pub allowed_hosts: Vec<String>,
    /// Hosts the browser never opens, with their subdomains.
    pub blocked_hosts: Vec<String>,
    /// Offer `browser.eval`, which runs the model's JavaScript in a page.
    pub allow_eval: bool,
    /// Longest page snapshot the model gets, in characters.
    pub snapshot_max_chars: usize,
}

impl BrowserConfig {
    /// Allowed `max_tabs`.
    pub const MAX_TABS: RangeInclusive<usize> = 1..=20;
    /// Allowed `idle_close_minutes`: up to a day.
    pub const IDLE_MINUTES: RangeInclusive<u64> = 1..=1_440;
    /// Allowed `snapshot_max_chars`.
    pub const SNAPSHOT_CHARS: RangeInclusive<usize> = 1_000..=50_000;

    /// Checks ranges, the attach address and the host lists.
    pub fn validate(&self) -> Result<(), String> {
        let range = |name: &str, ok: bool, low: String, high: String| {
            if ok {
                Ok(())
            } else {
                Err(format!("browser.{name} must be between {low} and {high}"))
            }
        };
        let (low, high) = (Self::MAX_TABS.start(), Self::MAX_TABS.end());
        range(
            "max_tabs",
            Self::MAX_TABS.contains(&self.max_tabs),
            low.to_string(),
            high.to_string(),
        )?;
        let (low, high) = (Self::IDLE_MINUTES.start(), Self::IDLE_MINUTES.end());
        range(
            "idle_close_minutes",
            Self::IDLE_MINUTES.contains(&self.idle_close_minutes),
            low.to_string(),
            high.to_string(),
        )?;
        let (low, high) = (Self::SNAPSHOT_CHARS.start(), Self::SNAPSHOT_CHARS.end());
        range(
            "snapshot_max_chars",
            Self::SNAPSHOT_CHARS.contains(&self.snapshot_max_chars),
            low.to_string(),
            high.to_string(),
        )?;
        if let Some(url) = &self.cdp_url {
            if self.engine != BrowserEngine::Chrome {
                return Err("browser.cdp_url works only with engine = \"chrome\"".into());
            }
            let scheme = url.split_once("://").map(|(s, _)| s);
            if !matches!(scheme, Some("http" | "ws")) {
                return Err("browser.cdp_url must be an http:// or ws:// address".into());
            }
        }
        let hosts = self.allowed_hosts.iter().chain(&self.blocked_hosts);
        if let Some(bad) = hosts.into_iter().find(|h| !is_host(h)) {
            return Err(format!(
                "browser host {bad:?} must be a host name or IP address without scheme or path"
            ));
        }
        Ok(())
    }
}

/// A bare host: letters, digits, dots, hyphens and the colons of IPv6.
fn is_host(text: &str) -> bool {
    !text.is_empty()
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b".-:".contains(&b))
}

impl Default for BrowserConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            engine: BrowserEngine::Chrome,
            executable: None,
            cdp_url: None,
            headless: true,
            display: None,
            sandbox: true,
            profile_dir: None,
            max_tabs: 4,
            idle_close_minutes: 30,
            allowed_hosts: Vec::new(),
            blocked_hosts: Vec::new(),
            allow_eval: false,
            snapshot_max_chars: 6_000,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{BrowserConfig, BrowserEngine};

    #[test]
    fn hosts_and_attach_addresses_are_checked() {
        assert_eq!(BrowserConfig::default().validate(), Ok(()));
        let with = |f: fn(&mut BrowserConfig)| {
            let mut config = BrowserConfig::default();
            f(&mut config);
            config.validate()
        };
        assert!(with(|c| c.allowed_hosts = vec!["127.0.0.1".into(), "::1".into()]).is_ok());
        assert!(with(|c| c.blocked_hosts = vec!["https://x.example/".into()]).is_err());
        assert!(with(|c| c.cdp_url = Some("http://127.0.0.1:9222".into())).is_ok());
        assert!(with(|c| c.cdp_url = Some("file:///tmp/x".into())).is_err());
        assert!(with(|c| c.max_tabs = 0).is_err());
        assert!(
            with(|c| {
                c.engine = BrowserEngine::Firefox;
                c.cdp_url = Some("http://127.0.0.1:9222".into());
            })
            .is_err()
        );
    }
}
