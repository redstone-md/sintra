//! Saving a room for a restart and bringing a saved one back. The music code
//! reports queued tracks through [`Room::track_queued`]; everything else
//! about persistence stays here.

use super::Room;
use super::music::key;
use super::requests::{Reply, Requester, open_first};
use sintra_shared::Locale;
use sintra_voice::{SavedTrack, VoiceSnapshot};
use songbird::tracks::{PlayMode, TrackHandle};
use songbird::{Event, EventContext, EventHandler, TrackEvent};
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError, Weak};
use std::time::Duration;

/// Who a request brought back after a restart answers: nobody.
const QUIET: Requester = Requester {
    user: 0,
    locale: Locale::En,
    reply: Reply::Quiet,
};

/// A queued track as it would be saved, and where playback of it began.
struct Queued {
    track: SavedTrack,
    start: Duration,
}

#[derive(Default)]
struct State {
    /// Set when the room closes: a closed room is never saved again, so
    /// leaving or shutting down cannot overwrite the last real state.
    closed: bool,
    tracks: HashMap<u128, Queued>,
    /// The last snapshot sent, to skip writing an unchanged one.
    last: Option<VoiceSnapshot>,
}

/// What a room needs to save itself.
#[derive(Default)]
pub(super) struct RoomMemory {
    state: Mutex<State>,
}

impl RoomMemory {
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stops all saving for this room.
    pub(super) fn close(&self) {
        self.lock().closed = true;
    }
}

/// Saves the room when a track ends and the queue moves on.
struct TrackEnded(Weak<Room>);

#[async_trait::async_trait]
impl EventHandler for TrackEnded {
    async fn act(&self, _ctx: &EventContext<'_>) -> Option<Event> {
        if let Some(room) = self.0.upgrade() {
            // Not awaited here: songbird's event task must not wait on the mixer.
            tokio::spawn(async move { room.remember().await });
        }
        None
    }
}

impl Room {
    /// Records a track the music code queued, `start` into it.
    pub(super) fn track_queued(&self, handle: &TrackHandle, track: SavedTrack, start: Duration) {
        if self.settings.memory.is_none() {
            return;
        }
        let _ = handle.add_event(Event::Track(TrackEvent::End), TrackEnded(self.me.clone()));
        self.memory
            .lock()
            .tracks
            .insert(key(handle), Queued { track, start });
    }

    /// Saves the channel, queue, position and volume, unless unchanged.
    pub(crate) async fn remember(&self) {
        let Some(memory) = &self.settings.memory else {
            return;
        };
        let handles = self.queue().await.current_queue();
        let playing = match handles.first() {
            Some(handle) => handle.get_info().await.ok(),
            None => None,
        };
        let (volume, muted_from) = self.mix().levels();
        // Requests still being searched come after every found track, as
        // they will play.
        let searching = self.requests.queries();
        // Held until sent, so a snapshot never lands after `close`.
        let mut state = self.memory.lock();
        if state.closed {
            return;
        }
        let live: Vec<u128> = handles.iter().map(key).collect();
        state.tracks.retain(|id, _| live.contains(id));
        let queue = live
            .iter()
            .filter_map(|id| state.tracks.get(id))
            .collect::<Vec<_>>();
        let position = match (queue.first(), &playing) {
            (Some(first), Some(info)) if !is_live(&first.track) => first.start + info.position,
            _ => Duration::ZERO,
        };
        let snapshot = VoiceSnapshot {
            channel: self.channel.get(),
            volume,
            muted_from,
            paused: playing.is_some_and(|info| matches!(info.playing, PlayMode::Pause)),
            queue: queue
                .into_iter()
                .map(|q| q.track.clone())
                .chain(searching.into_iter().map(SavedTrack::Pending))
                .collect(),
            position_ms: u64::try_from(position.as_millis()).unwrap_or(u64::MAX),
        };
        if state.last.as_ref() != Some(&snapshot) {
            memory.remember(self.guild.get(), &snapshot);
            state.last = Some(snapshot);
        }
    }

    /// Brings back a saved room's volume and queue. The first track resumes
    /// where it was; radio starts afresh. Requests still being searched are
    /// searched again.
    pub(crate) async fn restore(&self, saved: VoiceSnapshot) {
        self.mix()
            .restore(saved.volume, saved.muted_from, self.settings.volume_ceiling);
        let resume_at = Duration::from_millis(saved.position_ms);
        for (index, entry) in saved.queue.into_iter().enumerate() {
            let start = if index == 0 {
                resume_at
            } else {
                Duration::ZERO
            };
            let queued = match entry {
                SavedTrack::Resolved(track) => {
                    let client = self.live.client.clone();
                    match open_first(vec![track], &self.settings, client, start).await {
                        Ok(found) => {
                            self.enqueue(found, start).await;
                            Ok(())
                        }
                        Err(error) => Err(error),
                    }
                }
                SavedTrack::Pending(query) => self.play(query, QUIET).await.map(drop),
            };
            if let Err(error) = queued {
                tracing::info!(guild = %self.guild, error = %error.message(), "a saved track did not come back");
            }
            if index == 0 && saved.paused {
                let _ = self.queue().await.pause();
            }
        }
        self.remember().await;
    }
}

fn is_live(track: &SavedTrack) -> bool {
    matches!(track, SavedTrack::Resolved(track) if track.live)
}
