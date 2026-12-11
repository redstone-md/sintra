//! Follows the account's event stream: challenges from known players are
//! announced or accepted, every game that starts gets its own stream, and
//! the end of a game is announced. The stream reconnects with a growing
//! pause, and waits out Lichess's rate limit.

use crate::application::note;
use crate::application::service::Lichess;
use crate::domain::account::Account;
use crate::domain::challenge::Challenge;
use crate::domain::error::LichessError;
use crate::domain::game::AccountEvent;
use crate::domain::ports::{GameTurn, GameTurns};
use backon::{BackoffBuilder, ExponentialBuilder};
use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

/// Pause before asking again when no token is set or the account is not a
/// BOT account: the owner has to act first.
const CHECK_AGAIN: Duration = Duration::from_secs(300);
/// Shortest and longest pause between reconnections.
const MIN_RETRY: Duration = Duration::from_secs(1);
const MAX_RETRY: Duration = Duration::from_secs(60);

/// Runs the account's events and starts turns through `turns`.
pub struct LichessRunner {
    pub(crate) lichess: Arc<Lichess>,
    turns: Arc<dyn GameTurns>,
    pub(crate) following: Mutex<HashSet<String>>,
    pub(crate) announced: Mutex<HashMap<String, usize>>,
}

impl LichessRunner {
    /// A runner over `lichess`.
    pub fn new(lichess: Arc<Lichess>, turns: Arc<dyn GameTurns>) -> Arc<Self> {
        Arc::new(Self {
            lichess,
            turns,
            following: Mutex::new(HashSet::new()),
            announced: Mutex::new(HashMap::new()),
        })
    }

    /// The pauses between reconnections.
    pub(crate) fn backoff() -> impl Iterator<Item = Duration> {
        ExponentialBuilder::default()
            .with_min_delay(MIN_RETRY)
            .with_max_delay(MAX_RETRY)
            .with_jitter()
            .without_max_times()
            .build()
    }

    /// Runs until `stop` completes.
    pub async fn run(self: Arc<Self>, stop: impl Future<Output = ()>) {
        tokio::pin!(stop);
        if !self.lichess.config().enabled {
            tracing::info!("lichess disabled");
            stop.await;
            return;
        }
        let mut backoff = Self::backoff();
        loop {
            let mut connected = false;
            let result = tokio::select! {
                () = &mut stop => return,
                result = self.follow_events(&mut connected) => result,
            };
            if connected {
                backoff = Self::backoff();
            }
            let pause = match result {
                Ok(()) => backoff.next().unwrap_or(MAX_RETRY),
                Err(
                    error @ (LichessError::NoToken
                    | LichessError::NotBot { .. }
                    | LichessError::Unauthorized),
                ) => {
                    tracing::warn!(%error, "lichess events paused");
                    CHECK_AGAIN
                }
                Err(LichessError::RateLimited(seconds)) => Duration::from_secs(seconds),
                Err(error) => {
                    tracing::info!(%error, "lichess event stream lost");
                    backoff.next().unwrap_or(MAX_RETRY)
                }
            };
            tokio::select! {
                () = &mut stop => return,
                () = tokio::time::sleep(pause) => {}
            }
        }
    }

    /// Reads the event stream until it ends.
    pub async fn follow_events(self: &Arc<Self>, connected: &mut bool) -> Result<(), LichessError> {
        let account = self.lichess.bot_account().await?;
        let mut stream = self.lichess.client.stream("/api/stream/event").await?;
        *connected = true;
        tracing::info!(account = %account.id, "following lichess events");
        while let Some(event) = stream.next::<AccountEvent>().await {
            match event? {
                AccountEvent::GameStart { game } => self.follow_game(&game.game_id, &account),
                AccountEvent::GameFinish { game } => {
                    lock(&self.announced).remove(&game.game_id);
                    self.start(note::finished(&game)).await;
                }
                AccountEvent::Challenge { challenge } => {
                    self.challenged(&challenge, &account).await;
                }
                AccountEvent::Other => {}
            }
        }
        Ok(())
    }

    /// Starts a stream for a game unless one runs.
    fn follow_game(self: &Arc<Self>, id: &str, account: &Account) {
        if !lock(&self.following).insert(id.to_owned()) {
            return;
        }
        let runner = self.clone();
        let (id, me) = (id.to_owned(), account.id.clone());
        tokio::spawn(async move { runner.play_game(id, me).await });
    }

    /// Announces or accepts a challenge from a known player; challenges
    /// from anyone else, and Sintra's own, are left alone.
    async fn challenged(&self, challenge: &Challenge, account: &Account) {
        let Some(challenger) = challenge.challenger.as_ref() else {
            return;
        };
        if challenger.is(&account.id) {
            return;
        }
        let config = self.lichess.config();
        let Some(person) = challenger.handle().and_then(|h| config.person_of(h)) else {
            tracing::debug!(challenge = %challenge.id, "challenge from an unknown player left alone");
            return;
        };
        let person = person.to_owned();
        if config.auto_accept {
            match self.lichess.accept(&challenge.id).await {
                Ok(_) => return self.start(note::accepted(challenge, &person)).await,
                Err(error) => tracing::warn!(%error, "cannot accept a lichess challenge"),
            }
        }
        self.start(note::challenged(challenge, &person)).await;
    }

    /// Starts a turn in the reply conversation.
    pub(crate) async fn start(&self, note: String) {
        let turn = GameTurn {
            target: self.lichess.reply_target(),
            note,
        };
        if let Err(error) = self.turns.start(turn).await {
            tracing::warn!(error = %error.message(), "lichess turn not started");
        }
    }
}

pub(crate) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}
