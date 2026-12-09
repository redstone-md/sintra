//! The shared secret that guards the API.

use crate::domain::error::GatewayError;
use subtle::ConstantTimeEq;

/// A bearer token of at least [`GatewayToken::MIN_LEN`] characters.
#[derive(Clone)]
pub struct GatewayToken(String);

impl GatewayToken {
    /// Shortest accepted token, in characters.
    pub const MIN_LEN: usize = 32;

    /// Accepts a token that is long enough to resist guessing.
    pub fn new(value: impl Into<String>) -> Result<Self, GatewayError> {
        let value = value.into();
        if value.chars().count() < Self::MIN_LEN {
            return Err(GatewayError::WeakToken {
                min_len: Self::MIN_LEN,
            });
        }
        Ok(Self(value))
    }

    /// Compares in constant time so response timing does not reveal a prefix.
    pub fn matches(&self, candidate: &str) -> bool {
        self.0.as_bytes().ct_eq(candidate.as_bytes()).into()
    }
}

impl std::fmt::Debug for GatewayToken {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("GatewayToken(<redacted>)")
    }
}
