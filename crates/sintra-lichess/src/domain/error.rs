//! What can go wrong with Lichess, in words the model can pass on.

use sintra_shared::{DomainError, ErrorKind};

/// A failed Lichess call.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LichessError {
    /// `[lichess] enabled` is off.
    #[error("Lichess is turned off; the owner sets [lichess] enabled = true in sintra.toml")]
    Disabled,
    /// No token in the environment or the secrets file.
    #[error(
        "LICHESS_TOKEN is not set. Create a personal API token with the bot:play scope at lichess.org/account/oauth/token and store it in the dashboard (Settings → Automation → Lichess) or the environment"
    )]
    NoToken,
    /// The token was refused or lacks `bot:play`.
    #[error("Lichess refused the token: it is wrong, revoked or lacks the bot:play scope")]
    Unauthorized,
    /// The account is a normal account; the Bot API needs a BOT one.
    #[error(
        "Lichess account {username} is not a BOT account. Playing by itself is allowed only through the Bot API with a BOT account; Sintra does not play from a normal account. The account can be upgraded with POST /api/bot/account/upgrade (lichess.upgrade with confirm=true, owner only), which is irreversible and works only for an account that has never played a game, so a fresh account is usually needed"
    )]
    NotBot {
        /// The account's username.
        username: String,
    },
    /// Too many requests; retry after this many seconds.
    #[error("Lichess rate limit reached; try again in {0} s")]
    RateLimited(u64),
    /// Lichess answered with an error.
    #[error("Lichess refused it ({status}): {message}")]
    Api {
        /// HTTP status.
        status: u16,
        /// Lichess's own message, shortened.
        message: String,
    },
    /// No such game or challenge.
    #[error("not found on Lichess: {0}")]
    NotFound(String),
    /// A move that is not legal in the position, or not a move.
    #[error("{0}")]
    IllegalMove(String),
    /// Bad arguments.
    #[error("{0}")]
    Invalid(String),
    /// Lichess cannot be reached.
    #[error("cannot reach Lichess: {0}")]
    Network(String),
}

impl From<LichessError> for DomainError {
    fn from(error: LichessError) -> Self {
        let kind = match error {
            LichessError::Disabled | LichessError::Network(_) | LichessError::RateLimited(_) => {
                ErrorKind::Unavailable
            }
            LichessError::NoToken | LichessError::Unauthorized | LichessError::NotBot { .. } => {
                ErrorKind::Forbidden
            }
            LichessError::NotFound(_) => ErrorKind::NotFound,
            LichessError::Api { .. } | LichessError::IllegalMove(_) | LichessError::Invalid(_) => {
                ErrorKind::Invalid
            }
        };
        DomainError::new(kind, error.to_string())
    }
}
