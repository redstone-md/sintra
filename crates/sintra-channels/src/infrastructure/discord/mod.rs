//! Discord adapter (feature `discord`): the serenity gateway over rustls for
//! text, and songbird for voice and music.

mod adapter;
mod commands;
mod connection;
mod direct;
mod error;
mod factory;
mod handler;
mod mapping;
mod outbound;
mod pending;
mod voice;
mod voice_commands;

pub use adapter::DiscordChannel;
pub use factory::{DISCORD, DiscordFactory};
pub use voice::{RecordingSettings, VoiceHub, VoiceSettings};
