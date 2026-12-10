//! The music queue, volume and ducking of a room.

use super::Room;
use super::inputs;
use sintra_media::{MusicQuery, Track as Found};
use sintra_shared::DomainError;
use sintra_voice::{SavedTrack, VoiceReport, VolumeChange};
use songbird::tracks::{Track, TrackHandle, TrackQueue};
use songbird::{Event, EventContext, EventHandler, TrackEvent};
use std::collections::HashMap;
use std::time::Duration;

/// A track id as a plain integer, so no uuid dependency is needed.
type Uuid = u128;

/// Volume state of a room.
pub(super) struct Mix {
    level: u8,
    muted_from: Option<u8>,
    ducked: bool,
    titles: HashMap<Uuid, String>,
}

impl Mix {
    /// Level at join, under the ceiling.
    pub const DEFAULT_LEVEL: u8 = 50;
    /// Music level while the assistant speaks, as a share of the normal one.
    const DUCK: f32 = 0.25;

    pub fn new(level: u8) -> Self {
        Self {
            level,
            muted_from: None,
            ducked: false,
            titles: HashMap::new(),
        }
    }

    /// Gain songbird applies to music tracks.
    pub fn gain(&self) -> f32 {
        let base = f32::from(self.level) / 100.0;
        if self.ducked { base * Self::DUCK } else { base }
    }

    /// The level and the level to unmute to, for saving.
    pub fn levels(&self) -> (u8, Option<u8>) {
        (self.level, self.muted_from)
    }

    /// Brings back saved levels, under the current ceiling.
    pub fn restore(&mut self, level: u8, muted_from: Option<u8>, ceiling: u8) {
        self.level = level.min(ceiling);
        self.muted_from = muted_from.map(|l| l.min(ceiling));
    }

    /// Applies a volume command and returns the report.
    pub fn change(&mut self, change: VolumeChange, ceiling: u8) -> VoiceReport {
        match change {
            VolumeChange::Mute => {
                if self.level > 0 {
                    self.muted_from = Some(self.level);
                }
                self.level = 0;
                VoiceReport::Muted
            }
            VolumeChange::Unmute => {
                self.level = self
                    .muted_from
                    .take()
                    .unwrap_or(Self::DEFAULT_LEVEL)
                    .min(ceiling);
                VoiceReport::Unmuted(self.level)
            }
            other => {
                self.muted_from = None;
                self.level = other.apply(self.level, ceiling);
                VoiceReport::Volume(self.level)
            }
        }
    }
}

/// Logs a track that failed to play, such as a dead stream.
struct TrackFailed(String);

#[async_trait::async_trait]
impl EventHandler for TrackFailed {
    async fn act(&self, _ctx: &EventContext<'_>) -> Option<Event> {
        tracing::warn!(title = %self.0, "a music track failed to play");
        None
    }
}

pub(super) fn key(handle: &TrackHandle) -> Uuid {
    handle.uuid().as_u128()
}

impl Room {
    pub(super) async fn queue(&self) -> TrackQueue {
        self.call.lock().await.queue().clone()
    }

    pub(super) fn mix(&self) -> std::sync::MutexGuard<'_, Mix> {
        self.mix.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Finds the query and queues the first candidate.
    pub(super) async fn play(&self, query: MusicQuery) -> Result<VoiceReport, DomainError> {
        let found = self.settings.catalog.find(&query).await?;
        let title = self.enqueue(found, Duration::ZERO).await?;
        let position = self.queue().await.len();
        Ok(if position <= 1 {
            VoiceReport::Playing(title)
        } else {
            VoiceReport::Queued(title)
        })
    }

    /// Queues the first of `candidates` that plays, `start` into it, and
    /// returns its title.
    pub(super) async fn enqueue(
        &self,
        candidates: Vec<Found>,
        start: Duration,
    ) -> Result<String, DomainError> {
        let (track, mut input) = inputs::first_playable(
            candidates,
            self.live.client.clone(),
            self.settings.ytdlp,
            start,
        )
        .await
        .ok_or_else(|| DomainError::unavailable("none of the found streams plays"))?;
        let preload = inputs::preload_time(&mut input)
            .await
            .map(|at| at.saturating_sub(start));
        let gain = self.mix().gain();
        // Not `enqueue`: it runs yt-dlp for metadata while holding the call
        // lock, which would stall speech, ducking and voice ticks meanwhile.
        let handle = self
            .call
            .lock()
            .await
            .enqueue_with_preload(Track::new(input).volume(gain), preload);
        let _ = handle.add_event(
            Event::Track(TrackEvent::Error),
            TrackFailed(track.title.clone()),
        );
        self.mix().titles.insert(key(&handle), track.title.clone());
        tracing::info!(guild = %self.guild, source = ?track.source, "queued a track");
        let title = track.title.clone();
        self.track_queued(&handle, SavedTrack::Resolved(track), start);
        Ok(title)
    }

    pub(super) async fn pause(&self) -> Result<VoiceReport, DomainError> {
        self.queue().await.pause().map_err(nothing_plays)?;
        Ok(VoiceReport::Paused)
    }

    pub(super) async fn resume(&self) -> Result<VoiceReport, DomainError> {
        self.queue().await.resume().map_err(nothing_plays)?;
        Ok(VoiceReport::Resumed)
    }

    pub(super) async fn stop(&self) -> Result<VoiceReport, DomainError> {
        self.queue().await.stop();
        self.mix().titles.clear();
        Ok(VoiceReport::Stopped)
    }

    pub(super) async fn skip(&self) -> Result<VoiceReport, DomainError> {
        let queue = self.queue().await;
        let next = queue.current_queue().get(1).map(|h| self.title(h));
        queue.skip().map_err(nothing_plays)?;
        Ok(VoiceReport::Skipped(next))
    }

    pub(super) async fn now_playing(&self) -> Option<String> {
        self.queue().await.current().map(|h| self.title(&h))
    }

    pub(super) async fn titles(&self) -> Vec<String> {
        let handles = self.queue().await.current_queue();
        let mut mix = self.mix();
        // Forget titles of tracks that have ended.
        let live: Vec<Uuid> = handles.iter().map(key).collect();
        mix.titles.retain(|k, _| live.contains(k));
        handles
            .iter()
            .map(|h| mix.titles.get(&key(h)).cloned().unwrap_or_default())
            .collect()
    }

    pub(super) async fn change_volume(&self, change: VolumeChange) -> VoiceReport {
        let report = self.mix().change(change, self.settings.volume_ceiling);
        self.apply_gain().await;
        report
    }

    /// Lowers the music under speech, or restores it.
    pub(super) async fn duck(&self, on: bool) {
        let changed = {
            let mut mix = self.mix();
            std::mem::replace(&mut mix.ducked, on) != on
        };
        if changed {
            self.apply_gain().await;
        }
    }

    async fn apply_gain(&self) {
        let gain = self.mix().gain();
        for handle in self.queue().await.current_queue() {
            let _ = handle.set_volume(gain);
        }
    }

    fn title(&self, handle: &TrackHandle) -> String {
        self.mix()
            .titles
            .get(&key(handle))
            .cloned()
            .unwrap_or_default()
    }
}

fn nothing_plays(_: songbird::error::ControlError) -> DomainError {
    DomainError::invalid("nothing is playing")
}

#[cfg(test)]
mod tests {
    use super::Mix;
    use sintra_voice::{VoiceReport, VolumeChange};

    #[test]
    fn volume_respects_the_ceiling_and_mute_restores_the_level() {
        let mut mix = Mix::new(50);
        assert_eq!(
            mix.change(VolumeChange::Set(130), 100),
            VoiceReport::Volume(100)
        );
        assert_eq!(mix.change(VolumeChange::Mute, 100), VoiceReport::Muted);
        assert_eq!(mix.gain(), 0.0);
        assert_eq!(
            mix.change(VolumeChange::Unmute, 100),
            VoiceReport::Unmuted(100)
        );
        mix.ducked = true;
        assert!((mix.gain() - 0.25).abs() < 1e-6);
    }
}
