//! Maps serenity errors to domain errors. Raw network and gateway error text
//! is never passed on: it can carry request details nobody needs to read.

use serenity::Error;
use serenity::gateway::GatewayError;
use serenity::http::HttpError;
use sintra_shared::{DomainError, ErrorKind};

/// A secret-free domain error for a failed Discord request or connection.
pub(crate) fn domain_error(error: &Error) -> DomainError {
    match error {
        Error::Http(HttpError::UnsuccessfulRequest(response)) => {
            match response.status_code.as_u16() {
                401 => rejected_token(),
                403 => DomainError::new(
                    ErrorKind::Forbidden,
                    "the bot lacks a Discord permission here (Send Messages or View Channel)",
                ),
                404 => DomainError::new(ErrorKind::NotFound, "Discord channel not found"),
                429 => DomainError::unavailable("rate limited by Discord"),
                // Discord's own descriptions, such as "Missing Access", hold no secrets.
                status => DomainError::unavailable(format!(
                    "Discord API error {status}: {}",
                    response.error.message
                )),
            }
        }
        Error::Http(HttpError::Request(request)) if request.is_timeout() => {
            DomainError::unavailable("Discord did not answer in time")
        }
        Error::Http(_) | Error::Io(_) | Error::Tungstenite(_) => {
            DomainError::unavailable("network error reaching Discord")
        }
        Error::Gateway(GatewayError::InvalidAuthentication) => rejected_token(),
        Error::Gateway(GatewayError::DisallowedGatewayIntents) => DomainError::new(
            ErrorKind::Forbidden,
            "enable the Message Content intent for the bot in the Discord developer portal",
        ),
        Error::Gateway(_) => DomainError::unavailable("the Discord gateway closed the connection"),
        _ => DomainError::unavailable("unexpected response from Discord"),
    }
}

fn rejected_token() -> DomainError {
    DomainError::new(ErrorKind::Forbidden, "Discord rejected DISCORD_BOT_TOKEN")
}
