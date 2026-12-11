//! The live feed: activity events as they happen, a tick every second, and
//! the state a newly connected dashboard starts from.

use crate::application::clock::now_ms;
use crate::domain::activity::{Activity, LiveRoom, LiveSnapshot, LiveTurn, Phase};
use crate::domain::trace::TurnTrace;
use std::collections::{BTreeMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use tokio::sync::broadcast;

/// Finished turns kept for the waterfall.
pub const RECENT_TURNS: usize = 30;
/// Turns shown as in progress; a trace that never finished is forgotten
/// once this many newer ones started.
const LIVE_TURNS: usize = 64;
/// Events buffered per subscriber; a slower dashboard skips ahead.
const FEED_BUFFER: usize = 512;

/// One message of the feed.
#[derive(Debug, Clone)]
pub enum Feed {
    /// Something happened.
    Activity(Arc<Activity>),
    /// A second passed and the gauges were sampled; unix seconds.
    Tick(u64),
}

#[derive(Default)]
struct State {
    turns: BTreeMap<u64, LiveTurn>,
    rooms: BTreeMap<String, LiveRoom>,
    recent: VecDeque<TurnTrace>,
}

/// The live feed and its current state.
pub struct Hub {
    feed: broadcast::Sender<Feed>,
    state: Mutex<State>,
}

static HUB: OnceLock<Arc<Hub>> = OnceLock::new();

/// Sends `activity` to the installed hub; nothing happens without one, as in
/// tests and CLI commands.
pub fn emit(activity: Activity) {
    if let Some(hub) = HUB.get() {
        hub.publish(activity);
    }
}

impl Hub {
    /// A hub without subscribers.
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            feed: broadcast::channel(FEED_BUFFER).0,
            state: Mutex::default(),
        })
    }

    /// Makes it the hub [`emit`] reaches; `false` when one was installed.
    pub fn install(self: &Arc<Self>) -> bool {
        HUB.set(self.clone()).is_ok()
    }

    /// The installed hub.
    pub fn installed() -> Option<&'static Arc<Hub>> {
        HUB.get()
    }

    /// Receives the feed from now on.
    pub fn subscribe(&self) -> broadcast::Receiver<Feed> {
        self.feed.subscribe()
    }

    /// Announces a sampled second.
    pub fn tick(&self, t: u64) {
        let _ = self.feed.send(Feed::Tick(t));
    }

    /// What is happening now.
    pub fn snapshot(&self) -> LiveSnapshot {
        let state = self.lock();
        LiveSnapshot {
            turns: state.turns.values().cloned().collect(),
            rooms: state.rooms.values().cloned().collect(),
            recent: state.recent.iter().cloned().collect(),
        }
    }

    /// Updates the state and sends `activity` to the subscribers.
    pub fn publish(&self, activity: Activity) {
        self.apply(&activity);
        let _ = self.feed.send(Feed::Activity(Arc::new(activity)));
    }

    fn apply(&self, activity: &Activity) {
        let mut state = self.lock();
        match activity {
            Activity::Stage {
                turn,
                channel,
                voice,
                stage,
                label,
                phase: Phase::Start,
                ..
            } => {
                let live = LiveTurn {
                    turn: *turn,
                    channel: channel.clone(),
                    voice: *voice,
                    stage: *stage,
                    label: label.clone(),
                    since_ms: now_ms(),
                };
                state.turns.insert(*turn, live);
                while state.turns.len() > LIVE_TURNS {
                    state.turns.pop_first();
                }
            }
            Activity::Turn { trace } => {
                state.turns.remove(&trace.turn);
                state.recent.push_back(trace.clone());
                while state.recent.len() > RECENT_TURNS {
                    state.recent.pop_front();
                }
            }
            Activity::Room { room, open: true } => {
                state.rooms.entry(room.clone()).or_insert_with(|| LiveRoom {
                    room: room.clone(),
                    ..LiveRoom::default()
                });
            }
            Activity::Room { room, open: false } => {
                state.rooms.remove(room);
            }
            Activity::Speaking {
                room,
                speaker,
                speaking,
            } => {
                if let Some(live) = state.rooms.get_mut(room) {
                    live.speaking.retain(|s| s != speaker);
                    if *speaking {
                        live.speaking.push(speaker.clone());
                    }
                }
            }
            Activity::Music { room, playing } => {
                if let Some(live) = state.rooms.get_mut(room) {
                    live.music = *playing;
                }
            }
            _ => {}
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
