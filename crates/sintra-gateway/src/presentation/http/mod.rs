//! The axum HTTP server.

pub mod auth;
pub mod chatgpt;
pub mod error;
pub mod extensions;
pub mod handlers;
pub mod router;
pub mod server;

#[cfg(test)]
mod tests;
