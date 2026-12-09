//! Telegram adapter (feature `telegram`): long polling through teloxide over rustls.

mod adapter;
mod error;
mod factory;
mod mapping;
mod members;
mod poller;

pub use adapter::TelegramChannel;
pub use factory::{TELEGRAM, TelegramFactory};
