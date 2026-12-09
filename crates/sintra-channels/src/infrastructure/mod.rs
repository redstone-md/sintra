//! Platform adapters behind cargo features, and the state they share.

#[cfg(feature = "discord")]
pub mod discord;
pub(crate) mod members;
#[cfg(feature = "telegram")]
pub mod telegram;
