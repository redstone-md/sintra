//! Discord text adapter (feature `discord`): the serenity gateway over rustls.

mod adapter;
mod connection;
mod error;
mod factory;
mod handler;
mod mapping;

pub use adapter::DiscordChannel;
pub use factory::{DISCORD, DiscordFactory};
