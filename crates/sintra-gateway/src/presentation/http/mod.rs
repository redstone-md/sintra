//! The axum HTTP server.

pub mod auth;
pub mod browser;
pub mod chatgpt;
pub mod error;
pub mod extensions;
pub mod handlers;
pub mod memory;
pub mod metrics;
pub mod recognition;
pub mod recordings;
pub mod router;
pub mod server;
pub mod sounds;
pub mod users;
pub mod voices;
pub mod watches;

#[cfg(test)]
mod tests;
