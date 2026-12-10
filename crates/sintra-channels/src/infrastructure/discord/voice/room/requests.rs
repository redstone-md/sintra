//! Play requests: answered at once, searched in the background, played in
//! the order asked, with a notice where the request came from.

use super::super::settings::VoiceSettings;
use super::Room;
use super::inputs;
use serenity::all::{ChannelId, CreateAllowedMentions, CreateMessage};
use sintra_media::{MusicQuery, Released, RequestKind, RequestQueue, Submitted, Track};
use sintra_shared::{DomainError, Locale};
use sintra_voice::VoiceReport;
use songbird::input::Input;
use songbird::tracks::PlayMode;
use std::sync::{Arc, Weak};
use std::time::Duration;
use tokio::sync::mpsc;
use tokio::task::JoinHandle;

/// Searches running at once per room; each is a yt-dlp or HTTP call.
const CONCURRENT_SEARCHES: usize = 2;
/// Requests waiting for their search per room.
const MAX_WAITING: usize = 10;
/// A repeat of the same request, or of the same found track, by the same
/// person within this window is ignored: an LLM retrying a slow tool call
/// once queued one link dozens of times.
pub(super) const REPEAT_WINDOW: Duration = Duration::from_secs(10);

/// Where the outcome of a request is told.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reply {
    /// Spoken in the room: the request was spoken.
    Speak,
    /// Posted in the text conversation the request was typed in.
    Text(ChannelId),
    /// Told nobody: a request brought back after a restart.
    Quiet,
}

/// Who asked for a track and how to tell them what came of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Requester {
    /// Discord user id.
    pub user: u64,
    /// Language of the notice.
    pub locale: Locale,
    /// Where the notice goes.
    pub reply: Reply,
}

/// A found track, opened, with the time to preload the next one.
pub(super) struct Found {
    pub track: Track,
    pub input: Input,
    pub preload: Option<Duration>,
}

/// The room's background searches.
pub(super) type Requests = RequestQueue<Requester, Found>;

/// A queue and the task that plays what its searches find, in order.
pub(super) fn requests(room: Weak<Room>) -> (Requests, JoinHandle<()>) {
    let (queue, released) = RequestQueue::new(CONCURRENT_SEARCHES, MAX_WAITING, REPEAT_WINDOW);
    (queue, tokio::spawn(play_released(room, released)))
}

async fn play_released(
    room: Weak<Room>,
    mut released: mpsc::UnboundedReceiver<Released<Requester, Found>>,
) {
    while let Some(item) = released.recv().await {
        let Some(room) = room.upgrade() else {
            return;
        };
        room.release(item).await;
    }
}

/// Searches the catalogue and opens the first candidate that plays.
async fn search(
    settings: Arc<VoiceSettings>,
    client: reqwest_serenity::Client,
    query: MusicQuery,
) -> Result<Found, DomainError> {
    let found = settings.catalog.find(&query).await?;
    open_first(found, &settings, client, Duration::ZERO).await
}

/// Opens the first of `candidates` that plays, `start` into it.
pub(super) async fn open_first(
    candidates: Vec<Track>,
    settings: &VoiceSettings,
    client: reqwest_serenity::Client,
    start: Duration,
) -> Result<Found, DomainError> {
    let (track, mut input) = inputs::first_playable(candidates, client, settings.ytdlp, start)
        .await
        .ok_or_else(|| DomainError::unavailable("none of the found streams plays"))?;
    let preload = inputs::preload_time(&mut input)
        .await
        .map(|at| at.saturating_sub(start));
    Ok(Found {
        track,
        input,
        preload,
    })
}

impl Room {
    /// Accepts a play request and starts its search; returns at once.
    pub(super) async fn play(
        &self,
        query: MusicQuery,
        requester: Requester,
    ) -> Result<VoiceReport, DomainError> {
        let generic = query.source.is_none()
            && self.settings.catalog.classify(&query) == RequestKind::Generic;
        let query = if generic {
            match self.generic().await {
                Ok(query) => query,
                Err(report) => return Ok(report),
            }
        } else {
            query
        };
        let text = query.text.clone();
        let owner = requester.user.to_string();
        let searched = search(
            self.settings.clone(),
            self.live.client.clone(),
            query.clone(),
        );
        match self.requests.submit(&owner, query, requester, searched)? {
            Submitted::Duplicate => Ok(VoiceReport::AlreadyRequested(text)),
            Submitted::Accepted { waiting } => {
                let position = self.queue().await.len() + waiting;
                tracing::info!(guild = %self.guild, position, "searching for a track");
                Ok(VoiceReport::Searching {
                    query: text,
                    position,
                })
            }
        }
    }

    /// What a request naming nothing means: the paused music resumed, the
    /// current track announced, the room's last request again, or the
    /// configured default. `Err` carries the report when none applies.
    async fn generic(&self) -> Result<MusicQuery, VoiceReport> {
        if let Some(current) = self.queue().await.current() {
            let paused = current
                .get_info()
                .await
                .is_ok_and(|info| info.playing == PlayMode::Pause);
            return Err(if paused {
                self.resume().await.unwrap_or(VoiceReport::Resumed)
            } else {
                VoiceReport::NowPlaying(self.now_playing().await)
            });
        }
        let last = self.mix().last_request.clone();
        let fallback = self.settings.default_request.clone().map(MusicQuery::new);
        last.or(fallback).ok_or(VoiceReport::NothingToPlay)
    }

    /// Plays or reports one finished search.
    async fn release(&self, item: Released<Requester, Found>) {
        match item {
            Released::Ready { query, meta, item } => {
                let repeat = self.mix().recent_tracks.repeat(
                    (meta.user, item.track.locator.clone()),
                    std::time::Instant::now(),
                );
                if repeat {
                    tracing::info!(guild = %self.guild, "skipping a track the same person just queued");
                    return;
                }
                let report = self.enqueue(item, Duration::ZERO).await;
                self.mix().last_request = Some(query);
                self.remember().await;
                self.notify(meta, &report).await;
            }
            Released::Failed { query, meta, error } => {
                tracing::info!(guild = %self.guild, error = %error.message(), "a music search failed");
                let report = VoiceReport::NotFound {
                    query: query.text,
                    reason: error.message().to_owned(),
                };
                self.remember().await;
                self.notify(meta, &report).await;
            }
        }
    }

    /// Tells the requester what came of their request.
    async fn notify(&self, to: Requester, report: &VoiceReport) {
        let text = report.text(to.locale);
        match to.reply {
            Reply::Quiet => {}
            Reply::Speak => self.say(&text, to.locale, Some(to.user)).await,
            Reply::Text(channel) => {
                let message = CreateMessage::new()
                    .content(text)
                    .allowed_mentions(CreateAllowedMentions::new());
                if let Err(error) = channel.send_message(&self.live.http, message).await {
                    tracing::warn!(guild = %self.guild, %error, "cannot post a music notice");
                }
            }
        }
    }
}
