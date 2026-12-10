//! Rejoining the voice rooms saved before a restart, once Discord's cache
//! knows who sits where.

use super::hub::VoiceHub;
use serenity::all::{ChannelId, GuildId};
use sintra_voice::{Rejoin, VoiceSnapshot};
use std::num::NonZeroU64;

impl VoiceHub {
    /// Rejoins every saved room whose channel still has people in it and
    /// lets the bot connect, and forgets the others: an empty room would be
    /// left again when alone. Guilds the bot is already in are skipped.
    /// Posts nothing; the music simply comes back.
    pub(crate) async fn restore(&self) {
        let (Some(memory), Ok(live)) = (self.memory(), self.live()) else {
            return;
        };
        for (id, saved) in memory.recall().await {
            let ids = NonZeroU64::new(id).zip(NonZeroU64::new(saved.channel));
            let Some((guild, channel)) = ids.map(|(g, c)| (GuildId::from(g), ChannelId::from(c)))
            else {
                memory.forget(id);
                continue;
            };
            if self.room(guild).await.is_some() {
                continue;
            }
            let humans = live.humans_in(guild, channel).len();
            match Rejoin::decide(humans, live.may_connect(guild, channel)) {
                Rejoin::Yes => {
                    let hub = self.clone();
                    tokio::spawn(async move { hub.rejoin(guild, channel, saved).await });
                }
                decision => {
                    tracing::info!(guild = %guild, ?decision, "not rejoining a saved voice channel");
                    memory.forget(id);
                }
            }
        }
    }

    async fn rejoin(&self, guild: GuildId, channel: ChannelId, saved: VoiceSnapshot) {
        match self.join(guild, channel).await {
            Ok(room) => {
                tracing::info!(guild = %guild, tracks = saved.queue.len(), "rejoined a saved voice channel");
                room.restore(saved).await;
            }
            Err(error) => {
                tracing::warn!(guild = %guild, error = %error.message(), "cannot rejoin a saved voice channel");
                if let Some(memory) = self.memory() {
                    memory.forget(guild.get());
                }
            }
        }
    }
}
