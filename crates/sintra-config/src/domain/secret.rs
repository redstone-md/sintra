//! Names and origins of provider keys.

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
        for bad in [
            "", "G", "groq_key", "1KEY", "KEY-NAME", "KEY NAME", "../KEY",
        ] {
            assert!(SecretName::parse(bad).is_none(), "{bad}");
        }
    }
}
