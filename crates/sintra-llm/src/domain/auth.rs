//! Why signing in to a ChatGPT account or renewing its tokens failed.

use crate::domain::error::ProviderError;

/// A ChatGPT sign-in failure. Messages never carry a token.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum AuthError {
    /// No account is signed in.
    #[error("not signed in to ChatGPT; run `sintra auth login chatgpt`")]
    NotSignedIn,
    /// The refresh token was rejected: the sign-in expired, was revoked or
    /// was used by another client.
    #[error("the ChatGPT sign-in expired or was revoked; sign in again")]
    Expired,
    /// The device code expired before the user confirmed it.
    #[error("the sign-in code expired; start again")]
    CodeExpired,
    /// The browser callback does not match the sign-in that was started.
    #[error("the sign-in callback does not match: {0}")]
    BadCallback(String),
    /// The auth server refused the request.
    #[error("the auth server refused: {0}")]
    Refused(String),
    /// The tokens name no ChatGPT account.
    #[error("the tokens carry no ChatGPT account id")]
    NoAccount,
    /// The auth server could not be reached.
    #[error("cannot reach the auth server: {0}")]
    Network(String),
    /// The auth file could not be read or written.
    #[error("{0}")]
    Storage(String),
}

impl From<AuthError> for ProviderError {
    fn from(error: AuthError) -> Self {
        match error {
            AuthError::Network(_) => ProviderError::Unavailable(error.to_string()),
            other => ProviderError::Misconfigured(other.to_string()),
        }
    }
}

impl From<sintra_config::SecretError> for AuthError {
    fn from(error: sintra_config::SecretError) -> Self {
        AuthError::Storage(error.to_string())
    }
}
