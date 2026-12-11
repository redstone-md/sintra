//! The music queue, volume and ducking of a room.

use super::Room;
use super::requests::{Found, REPEAT_WINDOW};
use sintra_media::MusicQuery;
use sintra_media::domain::recent::Recent;
use sintra_shared::DomainError;
use sintra_voice::{SavedTrack, VoiceReport, VolumeChange};
use songbird::tracks::{Track, TrackHandle, TrackQueue};
use songbird::{Event, EventContext, EventHandler, TrackEvent};
use std::collections::HashMap;
use std::time::Duration;

/// A track id as a plain integer, so no uuid dependency is needed.
type Uuid = u128;

/// Volume and queue state of a room.
pub(super) struct Mix {
    level: u8,
    muted_from: Option<u8>,
    ducked: bool,
    titles: HashMap<Uuid, String>,
    /// The last request that found something, repeated by "включи музыку".
    pub last_request: Option<MusicQuery>,
    /// Tracks queued per person lately, so a repeated request adds one.
    pub recent_tracks: Recent<(u64, String)>,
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
            last_request: None,
            recent_tracks: Recent::new(REPEAT_WINDOW),
        }
    }

    /// Gain songbird applies to music tracks: the level as a linear
    /// amplitude factor, so 30 % is 0.3, and a quarter of it while the
    /// assistant speaks.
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
                let wanted = other.apply(self.level, u8::MAX);
                self.level = other.apply(self.level, ceiling);
                if wanted > self.level {
                    VoiceReport::VolumeCapped(self.level)
                } else {
                    VoiceReport::Volume(self.level)
                }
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

    /// Queues an opened track, `start` into it, and reports whether it
    /// plays now.
    pub(super) async fn enqueue(&self, found: Found, start: Duration) -> VoiceReport {
        let Found {
            track,
            input,
            preload,
        } = found;
        let handle = {
            let mut call = self.call.lock().await;
            // The gain is read under the call lock, as `apply_gain` does, so
            // a duck ending meanwhile cannot leave this track ducked.
            let gain = self.mix().gain();
            // Not `enqueue`: it runs yt-dlp for metadata while holding the
            // call lock, which would stall speech, ducking and voice ticks.
            let input = self.tap_music(input);
            call.enqueue_with_preload(Track::new(input).volume(gain), preload)
        };
        let _ = handle.add_event(
            Event::Track(TrackEvent::Error),
            TrackFailed(track.title.clone()),
        );
        self.mix().titles.insert(key(&handle), track.title.clone());
        tracing::info!(guild = %self.guild, source = ?track.source, "queued a track");
        let position = self.queue().await.len();
        let report = if position <= 1 {
            VoiceReport::Playing(track.title.clone())
        } else {
            VoiceReport::Queued(track.title.clone())
        };
        self.track_queued(&handle, SavedTrack::Resolved(track), start);
        self.music_activity(true);
        report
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
        self.requests.clear();
        self.queue().await.stop();
        self.mix().titles.clear();
        self.music_activity(false);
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

    /// Titles found, the current one first, and requests still searched.
    pub(super) async fn queue_report(&self) -> VoiceReport {
        VoiceReport::Queue {
            titles: self.titles().await,
            searching: self
                .requests
                .queries()
                .into_iter()
                .map(|q| q.text)
                .collect(),
        }
    }

    async fn titles(&self) -> Vec<String> {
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
        let call = self.call.lock().await;
        let gain = self.mix().gain();
        for handle in call.queue().current_queue() {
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
            VoiceReport::VolumeCapped(100)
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
