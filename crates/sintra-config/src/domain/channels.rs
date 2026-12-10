//! The `[channels]` section: which chat platforms Sintra connects to.

use serde::{Deserialize, Serialize};

/// A chat platform Sintra has an adapter for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ChannelKind {
    /// Telegram bot, long polling.
    Telegram,
    /// Discord bot, text channels and direct messages.
    Discord,
}

impl ChannelKind {
    /// Every kind, in the order the dashboard lists them. This is the one list
    /// of channel tokens: [`SecretName::is_provider_key`](crate::SecretName::is_provider_key)
    /// refuses them all.
    pub const ALL: [Self; 2] = [Self::Telegram, Self::Discord];

    /// Channel id used in events, `acl.toml` accounts and history keys.
    pub fn id(self) -> &'static str {
        match self {
            Self::Telegram => "telegram",
            Self::Discord => "discord",
        }
    }

    /// Fixed name of the bot token in the environment or the secrets file.
    pub fn token_name(self) -> &'static str {
        match self {
            Self::Telegram => "TELEGRAM_BOT_TOKEN",
            Self::Discord => "DISCORD_BOT_TOKEN",
        }
    }
}

/// Settings of one channel. The token is not here: it is a secret.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelToggle {
    /// Connect when the token is set.
    #[serde(default)]
    pub enabled: bool,
}

/// `[channels.discord]`: the toggle and the voice settings.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct DiscordToggle {
    /// Connect when the token is set.
    #[serde(default)]
    pub enabled: bool,
    /// Join voice channels, listen and play music.
    #[serde(default = "default_true")]
    pub voice: bool,
    /// Follow the owner (people with the `owner` role in `acl.toml`) into
    /// voice channels.
    #[serde(default)]
    pub voice_auto_join: bool,
    /// Minutes alone in a voice channel before leaving it.
    #[serde(default = "default_idle_minutes")]
    pub voice_idle_minutes: u16,
}

fn default_true() -> bool {
    true
}

fn default_idle_minutes() -> u16 {
    5
}

impl Default for DiscordToggle {
    fn default() -> Self {
        Self {
            enabled: false,
            voice: true,
            voice_auto_join: false,
            voice_idle_minutes: default_idle_minutes(),
        }
    }
}

/// The `[channels]` section; every channel is off by default.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ChannelsConfig {
    /// `[channels.telegram]`.
    #[serde(default)]
    pub telegram: ChannelToggle,
    /// `[channels.discord]`.
    #[serde(default)]
    pub discord: DiscordToggle,
}

impl ChannelsConfig {
    /// Whether a channel is switched on.
    pub fn enabled(&self, kind: ChannelKind) -> bool {
        match kind {
            ChannelKind::Telegram => self.telegram.enabled,
            ChannelKind::Discord => self.discord.enabled,
        }
    }
}
