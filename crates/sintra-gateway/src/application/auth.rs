//! Checks the `Authorization` header against the gateway token.

use crate::domain::error::GatewayError;
use crate::domain::token::GatewayToken;

/// Bearer-token authorization. Every request must carry the token; the client
/// address and proxy headers are not trusted.
#[derive(Debug, Clone)]
pub struct TokenAuth {
    token: GatewayToken,
}

impl TokenAuth {
    /// Creates the check for one token.
    pub fn new(token: GatewayToken) -> Self {
        Self { token }
    }

    /// Accepts `Bearer <token>`; the scheme is case-insensitive per RFC 7235.
    pub fn authorize(&self, header: Option<&str>) -> Result<(), GatewayError> {
        let presented = header
            .and_then(|value| value.split_once(' '))
            .filter(|(scheme, _)| scheme.eq_ignore_ascii_case("bearer"))
            .map(|(_, token)| token.trim());
        match presented {
            Some(token) if self.token.matches(token) => Ok(()),
            _ => Err(GatewayError::Unauthorized),
        }
    }
}
