//! Maps Telegram request errors to domain errors. Network errors carry the
//! request URL, which holds the bot token, so their text is never passed on.

use sintra_shared::{DomainError, ErrorKind};
use teloxide::{ApiError, RequestError};

/// A secret-free domain error for a failed Telegram request.
pub(crate) fn domain_error(error: &RequestError) -> DomainError {
    match error {
        RequestError::Api(ApiError::InvalidToken) => {
            DomainError::new(ErrorKind::Forbidden, "Telegram rejected TELEGRAM_BOT_TOKEN")
        }
        RequestError::Api(ApiError::TerminatedByOtherGetUpdates) => {
            DomainError::unavailable("another process is receiving updates for this bot")
        }
        // Telegram's own descriptions, such as "chat not found", hold no secrets.
        RequestError::Api(api) => DomainError::unavailable(format!("Telegram API error: {api}")),
        RequestError::MigrateToChatId(_) => {
            DomainError::invalid("the group became a supergroup; write to the bot there")
        }
        RequestError::RetryAfter(_) => DomainError::unavailable("rate limited by Telegram"),
        RequestError::Network(network) if network.is_timeout() => {
            DomainError::unavailable("Telegram did not answer in time")
        }
        RequestError::Network(_) => DomainError::unavailable("network error reaching Telegram"),
        RequestError::InvalidJson { .. } | RequestError::Io(_) => {
            DomainError::unavailable("unexpected response from Telegram")
        }
    }
}

/// Whether polling must stop because retrying cannot succeed.
pub(crate) fn is_fatal(error: &RequestError) -> bool {
    matches!(
        error,
        RequestError::Api(ApiError::InvalidToken | ApiError::TerminatedByOtherGetUpdates)
    )
}
