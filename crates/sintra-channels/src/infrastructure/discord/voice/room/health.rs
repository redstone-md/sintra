//! The room's periodic check: a summary line at INFO, and a reconnect of
//! the voice connection when Discord announced a speaker whose audio never
//! decrypted, which a fresh connection with a new DAVE session cures.

use super::Room;
use super::watch::CHECK;
use std::sync::Weak;
use std::time::{Duration, Instant};
use tokio::task::JoinHandle;

/// Longest wait for a forced reconnect to complete.
const RECONNECT_TIMEOUT: Duration = Duration::from_secs(15);

/// Checks the room every [`CHECK`] until it is gone.
pub(super) fn spawn(room: Weak<Room>) -> JoinHandle<()> {
    tokio::spawn(async move {
        let mut tick = tokio::time::interval(CHECK);
        tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        tick.tick().await;
        loop {
            tick.tick().await;
            let Some(room) = room.upgrade() else {
                return;
            };
            room.check().await;
        }
    })
}

impl Room {
    async fn check(&self) {
        let now = Instant::now();
        let link = self.settings.speech.link();
        let (silent, summary, age, reconnect) = {
            let mut watch = self.watch();
            let silent = watch.silent(now);
            let reconnect = !silent.is_empty() && watch.may_reconnect(now);
            (
                silent,
                watch.summary(link),
                watch.transcript_age(now),
                reconnect,
            )
        };
        if let Some((c, link)) = summary {
            tracing::info!(
                guild = %self.guild,
                voice_packets = c.voice,
                undecoded = c.undecoded,
                unmapped_packets = c.unmapped,
                speakers_admitted = c.admitted,
                speakers_ignored = c.ignored,
                frames_sent = c.frames,
                frames_dropped = c.dropped,
                transcripts = c.transcripts,
                ignored = c.ignore,
                listen = c.listen,
                fast = c.fast,
                agent = c.agent,
                engine = link.as_str(),
                last_transcript_secs = ?age,
                "voice room summary"
            );
        }
        if silent.is_empty() {
            return;
        }
        tracing::warn!(
            guild = %self.guild,
            speakers = silent.len(),
            reconnect,
            "Discord announced a speaker but none of their audio was decrypted; \
             the DAVE session or their decryptor is not ready"
        );
        if reconnect {
            self.reconnect().await;
        }
    }

    /// Replaces the voice connection with a fresh one on the same channel,
    /// without leaving it: a new DAVE session and new SSRC announcements.
    /// Handlers, the queue and the main gateway's voice state stay.
    async fn reconnect(&self) {
        let connect = {
            let mut call = self.call.lock().await;
            let Some(info) = call.current_connection().cloned() else {
                return;
            };
            let driver: &mut songbird::Driver = &mut call;
            driver.leave();
            driver.connect(info)
        };
        match tokio::time::timeout(RECONNECT_TIMEOUT, connect).await {
            Ok(Ok(())) => tracing::info!(guild = %self.guild, "voice connection renewed"),
            Ok(Err(error)) => {
                tracing::warn!(guild = %self.guild, %error, "cannot renew the voice connection");
            }
            Err(_) => {
                tracing::warn!(guild = %self.guild, "renewing the voice connection timed out")
            }
        }
    }
}
