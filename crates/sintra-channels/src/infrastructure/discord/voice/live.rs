//! The Discord connection the voice side uses while the adapter runs.

use crate::domain::channel::InboundSink;
use serenity::all::{Cache, ChannelId, GuildId, Http, Permissions, UserId};
use sintra_shared::{ChannelId as SintraChannel, Locale};
use songbird::Songbird;
use std::sync::Arc;

/// Handles of a running adapter, replaced on every start.
#[derive(Clone)]
pub struct Live {
    /// Voice connections.
    pub songbird: Arc<Songbird>,
    /// REST client, for direct messages when speech is unavailable.
    pub http: Arc<Http>,
    /// Gateway cache with voice states.
    pub cache: Arc<Cache>,
    /// The host: resolves speakers and runs agent turns.
    pub sink: Arc<dyn InboundSink>,
    /// Sintra channel id of the adapter, `discord`.
    pub channel: SintraChannel,
    /// HTTP client for streams and yt-dlp, the reqwest songbird links.
    pub client: reqwest_serenity::Client,
}

impl Live {
    /// The voice channel `user` is in, preferring `guild` when given.
    pub fn locate(&self, user: UserId, guild: Option<GuildId>) -> Option<(GuildId, ChannelId)> {
        let in_guild = |id: GuildId| {
            self.cache
                .guild(id)
                .and_then(|g| g.voice_states.get(&user).and_then(|v| v.channel_id))
                .map(|channel| (id, channel))
        };
        guild
            .and_then(in_guild)
            .or_else(|| self.cache.guilds().into_iter().find_map(in_guild))
    }

    /// People other than bots in a voice channel.
    pub fn humans_in(&self, guild: GuildId, channel: ChannelId) -> Vec<UserId> {
        let Some(guild) = self.cache.guild(guild) else {
            return Vec::new();
        };
        guild
            .voice_states
            .values()
            .filter(|v| v.channel_id == Some(channel))
            .filter(|v| {
                let bot = v
                    .member
                    .as_ref()
                    .map(|m| m.user.bot)
                    .or_else(|| guild.members.get(&v.user_id).map(|m| m.user.bot));
                !bot.unwrap_or(false)
            })
            .map(|v| v.user_id)
            .collect()
    }

    /// Whether the bot may see and connect to `channel`. False when the
    /// channel is gone; true when the cache lacks the bot's member, so the
    /// join itself decides.
    pub fn may_connect(&self, guild: GuildId, channel: ChannelId) -> bool {
        let me = self.cache.current_user().id;
        let Some(guild) = self.cache.guild(guild) else {
            return false;
        };
        let Some(channel) = guild.channels.get(&channel) else {
            return false;
        };
        guild.members.get(&me).is_none_or(|member| {
            guild
                .user_permissions_in(channel, member)
                .contains(Permissions::VIEW_CHANNEL | Permissions::CONNECT)
        })
    }

    /// The name `user` goes by in `guild`.
    pub fn display_name(&self, guild: GuildId, user: UserId) -> String {
        self.cache
            .guild(guild)
            .and_then(|g| g.members.get(&user).map(|m| m.display_name().to_owned()))
            .unwrap_or_else(|| user.get().to_string())
    }

    /// Reply language of `user`: their `acl.toml` locale, else English.
    pub fn locale(&self, user: UserId) -> Locale {
        self.sink
            .locale(&self.channel, &user.get().to_string())
            .unwrap_or(Locale::En)
    }

    /// Whether `user` may run a command needing `capability` heard by `audience`.
    pub fn permits(&self, user: UserId, capability: &str, audience: usize) -> bool {
        self.sink
            .permits(&self.channel, &user.get().to_string(), capability, audience)
    }
}

/// A songbird manager that decodes received audio (48 kHz stereo) for the
/// speech pipeline. DAVE end-to-end encryption needs no switch: songbird
/// 0.6 negotiates it with `davey` for sending and receiving.
pub(crate) fn songbird() -> Arc<Songbird> {
    let config = songbird::Config::default().decode_mode(songbird::driver::DecodeMode::Decode(
        songbird::driver::DecodeConfig::default(),
    ));
    Songbird::serenity_from_config(config)
}

/// The HTTP client songbird fetches streams with. No overall timeout: a
/// radio stream lasts for hours; only connecting is bounded.
pub(crate) fn stream_client() -> Result<reqwest_serenity::Client, sintra_shared::DomainError> {
    reqwest_serenity::Client::builder()
        .use_rustls_tls()
        .connect_timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|_| sintra_shared::DomainError::unavailable("cannot build the stream HTTP client"))
}
