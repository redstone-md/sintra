//! Telegram adapter (feature `telegram`): long polling through teloxide over rustls.

mod adapter;
mod error;
mod factory;
mod mapping;
mod members;
mod menu;
mod offset;
mod poller;

pub use adapter::TelegramChannel;
pub use factory::{TELEGRAM, TelegramFactory};
