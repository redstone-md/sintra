//! The `[tools.web]` section: `web.search` providers and `web.fetch` limits.

use crate::domain::secret::SecretName;
use serde::{Deserialize, Serialize};
use std::ops::RangeInclusive;

/// A web search service `web.search` can query.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SearchProvider {
    /// A self-hosted SearXNG instance at `searxng_url`, no key.
    Searxng,
    /// Brave Search API, keys named `BRAVE_API_KEY*`.
    Brave,
    /// Tavily API, keys named `TAVILY_API_KEY*`.
    Tavily,
    /// DuckDuckGo's HTML page, no key.
    Duckduckgo,
}

impl SearchProvider {
    /// Every provider in the default order: the scraped page last, because
    /// it can change without notice.
    pub const ALL: [Self; 4] = [Self::Searxng, Self::Brave, Self::Tavily, Self::Duckduckgo];

    /// The prefix every key name of this provider starts with, if it needs a
    /// key. Names with these prefixes are refused as LLM provider keys, so a
    /// provider edit cannot send a search key elsewhere.
    pub fn key_prefix(self) -> Option<&'static str> {
        match self {
            Self::Brave => Some("BRAVE_API_KEY"),
            Self::Tavily => Some("TAVILY_API_KEY"),
            Self::Searxng | Self::Duckduckgo => None,
        }
    }

    /// The name used in the configuration and in logs.
    pub fn id(self) -> &'static str {
        match self {
            Self::Searxng => "searxng",
            Self::Brave => "brave",
            Self::Tavily => "tavily",
            Self::Duckduckgo => "duckduckgo",
        }
    }
}

/// The `[tools.web]` section.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct WebToolsConfig {
    /// Providers in the order they are tried; one that is not set up, fails
    /// or finds nothing hands over to the next.
    pub search_providers: Vec<SearchProvider>,
    /// Base URL of a SearXNG instance with the JSON format enabled.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub searxng_url: Option<String>,
    /// Names of the Brave keys, used in turn; a rate-limited key hands over
    /// to the next.
    pub brave_keys: Vec<String>,
    /// Names of the Tavily keys, used in turn.
    pub tavily_keys: Vec<String>,
    /// Results per search.
    pub max_results: usize,
    /// Largest response body `web.fetch` reads, in bytes.
    pub fetch_max_bytes: usize,
    /// Characters of page text `web.fetch` returns.
    pub fetch_max_chars: usize,
    /// Seconds one search or fetch may take.
    pub timeout_secs: u64,
}

impl WebToolsConfig {
    /// Allowed `max_results`.
    pub const MAX_RESULTS: RangeInclusive<usize> = 1..=10;
    /// Allowed `fetch_max_bytes`.
    pub const FETCH_MAX_BYTES: RangeInclusive<usize> = 16_384..=10_000_000;
    /// Allowed `fetch_max_chars`.
    pub const FETCH_MAX_CHARS: RangeInclusive<usize> = 500..=50_000;
    /// Allowed `timeout_secs`.
    pub const TIMEOUT_SECS: RangeInclusive<u64> = 1..=60;
    /// Most key names per provider.
    pub const MAX_KEYS: usize = 8;

    /// Key names configured for `provider`.
    pub fn keys(&self, provider: SearchProvider) -> &[String] {
        match provider {
            SearchProvider::Brave => &self.brave_keys,
            SearchProvider::Tavily => &self.tavily_keys,
            SearchProvider::Searxng | SearchProvider::Duckduckgo => &[],
        }
    }

    /// Checks the ranges, the provider list, the SearXNG URL and the key names.
    pub fn validate(&self) -> Result<(), String> {
        in_range("max_results", self.max_results, &Self::MAX_RESULTS)?;
        in_range(
            "fetch_max_bytes",
            self.fetch_max_bytes,
            &Self::FETCH_MAX_BYTES,
        )?;
        in_range(
            "fetch_max_chars",
            self.fetch_max_chars,
            &Self::FETCH_MAX_CHARS,
        )?;
        in_range("timeout_secs", self.timeout_secs, &Self::TIMEOUT_SECS)?;
        for (i, provider) in self.search_providers.iter().enumerate() {
            if self.search_providers[..i].contains(provider) {
                return Err(format!(
                    "tools.web.search_providers repeats {}",
                    provider.id()
                ));
            }
        }
        if let Some(url) = &self.searxng_url
            && !(url.starts_with("https://") || url.starts_with("http://"))
        {
            return Err("tools.web.searxng_url must start with http:// or https://".into());
        }
        for provider in [SearchProvider::Brave, SearchProvider::Tavily] {
            check_keys(provider, self.keys(provider))?;
        }
        Ok(())
    }
}

impl Default for WebToolsConfig {
    fn default() -> Self {
        Self {
            search_providers: SearchProvider::ALL.to_vec(),
            searxng_url: None,
            brave_keys: vec!["BRAVE_API_KEY".into()],
            tavily_keys: vec!["TAVILY_API_KEY".into()],
            max_results: 5,
            fetch_max_bytes: 2_000_000,
            fetch_max_chars: 4_000,
            timeout_secs: 15,
        }
    }
}

/// Key names must be variable names with the provider's prefix, such as
/// `BRAVE_API_KEY` or `BRAVE_API_KEY_2`.
fn check_keys(provider: SearchProvider, names: &[String]) -> Result<(), String> {
    let prefix = provider.key_prefix().unwrap_or_default();
    if names.len() > WebToolsConfig::MAX_KEYS {
        return Err(format!(
            "tools.web.{}_keys has more than {} names",
            provider.id(),
            WebToolsConfig::MAX_KEYS
        ));
    }
    for (i, name) in names.iter().enumerate() {
        if !name.starts_with(prefix) || !SecretName::is_storable(name) {
            return Err(format!(
                "tools.web.{}_keys: {name:?} must be a variable name starting with {prefix}",
                provider.id()
            ));
        }
        if names[..i].contains(name) {
            return Err(format!("tools.web.{}_keys repeats {name}", provider.id()));
        }
    }
    Ok(())
}

fn in_range<T: PartialOrd + std::fmt::Display>(
    name: &str,
    value: T,
    range: &RangeInclusive<T>,
) -> Result<(), String> {
    if range.contains(&value) {
        Ok(())
    } else {
        Err(format!(
            "tools.web.{name} must be between {} and {}",
            range.start(),
            range.end()
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{SearchProvider, WebToolsConfig};

    #[test]
    fn bad_web_settings_are_rejected() {
        assert!(WebToolsConfig::default().validate().is_ok());
        let repeated = WebToolsConfig {
            search_providers: vec![SearchProvider::Brave, SearchProvider::Brave],
            ..WebToolsConfig::default()
        };
        assert!(repeated.validate().is_err());
        let keys = |names: &[&str]| WebToolsConfig {
            brave_keys: names.iter().map(|n| (*n).to_owned()).collect(),
            ..WebToolsConfig::default()
        };
        assert!(
            keys(&["BRAVE_API_KEY", "BRAVE_API_KEY_2"])
                .validate()
                .is_ok()
        );
        assert!(keys(&["GROQ_API_KEY"]).validate().is_err());
        assert!(
            keys(&["BRAVE_API_KEY", "BRAVE_API_KEY"])
                .validate()
                .is_err()
        );
        let searxng = WebToolsConfig {
            searxng_url: Some("searx.lan".into()),
            ..WebToolsConfig::default()
        };
        assert!(searxng.validate().is_err());
    }
}
