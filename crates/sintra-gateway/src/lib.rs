//! HTTP gateway.
//!
//! Serves a token-protected JSON API under `/api/v1` and, optionally, the built
//! web dashboard. The API reads the loaded configuration and runs phrases
//! through the voice interpreter; it never exposes secret values.

pub mod application;
pub mod domain;
pub mod presentation;

pub use application::auth::TokenAuth;
pub use application::config_view::{ConfigService, EnvSecrets, SecretPresence};
pub use application::parse::ParseService;
pub use application::status::StatusService;
pub use domain::error::GatewayError;
pub use domain::token::GatewayToken;
pub use presentation::http::server::{Gateway, GatewayServices};
