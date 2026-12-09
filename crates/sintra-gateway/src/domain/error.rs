//! Why a gateway request or start-up failed.

/// Errors of the gateway use cases.
#[derive(Debug, thiserror::Error)]
pub enum GatewayError {
    /// The configured token is missing or too short.
    #[error("the gateway token must be at least {min_len} characters")]
    WeakToken {
        /// Required length in characters.
        min_len: usize,
    },
    /// The request carried no valid bearer token.
    #[error("unauthorized")]
    Unauthorized,
    /// The phrase is longer than allowed.
    #[error("phrase is longer than {max_chars} characters")]
    PhraseTooLong {
        /// Limit in characters.
        max_chars: usize,
    },
}
