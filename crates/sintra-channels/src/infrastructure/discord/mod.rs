//! Discord text adapter (feature `discord`): the serenity gateway over rustls.

mod adapter;
mod commands;
mod connection;
mod error;
mod factory;
mod handler;
mod mapping;
mod pending;

pub use adapter::DiscordChannel;
pub use factory::{DISCORD, DiscordFactory};
