//! Names and origins of provider keys, channel tokens and search keys.

use crate::domain::channels::ChannelKind;
use crate::domain::web_tools::SearchProvider;
use serde::Serialize;

/// Where a key was found. The process environment wins over the secrets file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SecretSource {
    /// A process environment variable.
    Env,
    /// The secrets file next to `sintra.toml`.
    File,
}

/// A validated key name, such as `GROQ_API_KEY`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct SecretName(String);

impl SecretName {
    /// Longest accepted name.
    pub const MAX_LEN: usize = 64;

    /// Accepts `^[A-Z][A-Z0-9_]{1,63}$`, the shape of an environment variable.
    pub fn parse(name: &str) -> Option<Self> {
        let mut chars = name.chars();
        let first_ok = chars.next().is_some_and(|c| c.is_ascii_uppercase());
        let rest_ok = chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
        let len_ok = (2..=Self::MAX_LEN).contains(&name.len());
        (first_ok && rest_ok && len_ok).then(|| Self(name.to_owned()))
    }

    /// Whether the dashboard may store this name in the secrets file: any
    /// variable name except Sintra's own (`SINTRA_GATEWAY_TOKEN`, ...).
    pub fn is_storable(name: &str) -> bool {
        Self::parse(name).is_some() && !name.starts_with("SINTRA_")
    }

    /// Whether a provider may use this name as its key. Sintra's own variables,
    /// the channel bot tokens and the web search keys are refused: whoever
    /// edits a provider chooses where its key is sent.
    pub fn is_provider_key(name: &str) -> bool {
        let search_key = SearchProvider::ALL
            .into_iter()
            .filter_map(SearchProvider::key_prefix)
            .any(|prefix| name.starts_with(prefix));
        Self::is_storable(name)
            && !search_key
            && !ChannelKind::ALL.iter().any(|k| k.token_name() == name)
    }

    /// The name as written.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[cfg(test)]
mod tests {
    use super::SecretName;

    #[test]
    fn only_environment_variable_names_are_accepted() {
        assert!(SecretName::parse("GROQ_API_KEY").is_some());
        assert!(!SecretName::is_provider_key("SINTRA_GATEWAY_TOKEN"));
        assert!(!SecretName::is_provider_key("TELEGRAM_BOT_TOKEN"));
        assert!(!SecretName::is_provider_key("BRAVE_API_KEY_2"));
        assert!(SecretName::is_storable("DISCORD_BOT_TOKEN"));
        for bad in [
            "", "G", "groq_key", "1KEY", "KEY-NAME", "KEY NAME", "../KEY",
        ] {
            assert!(SecretName::parse(bad).is_none(), "{bad}");
        }
    }
}
