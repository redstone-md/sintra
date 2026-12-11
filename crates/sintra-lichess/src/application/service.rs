//! The use cases of the `lichess.*` tools over one BOT account.

use crate::application::ids::{checked_id, checked_reason};
use crate::domain::account::Account;
use crate::domain::challenge::ChallengeRequest;
use crate::domain::error::LichessError;
use crate::domain::game::{GameEvent, Playing};
use crate::domain::ports::ReplyTarget;
use crate::domain::view::GameView;
use crate::infrastructure::client::LichessClient;
use sintra_config::{LichessConfig, LichessReply, SecretStore};
use sintra_identity::Directory;
use sintra_shared::Locale;
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard};

/// Longest chat message Lichess takes.
const MAX_CHAT: usize = 140;

/// Lichess as the tools and the event runner use it.
#[derive(Debug)]
pub struct Lichess {
    config: LichessConfig,
    pub(crate) client: LichessClient,
    directory: Directory,
    bot: Mutex<Option<Account>>,
    games: Mutex<HashMap<String, GameView>>,
    reply: Mutex<Option<ReplyTarget>>,
}

impl Lichess {
    /// The service of `[lichess]`, with the token from `secrets` and the
    /// people of `acl.toml`.
    pub fn new(
        config: LichessConfig,
        secrets: Arc<SecretStore>,
        directory: Directory,
    ) -> Result<Arc<Self>, LichessError> {
        let client = LichessClient::new(&config.base_url, secrets)?;
        Ok(Arc::new(Self {
            config,
            client,
            directory,
            bot: Mutex::new(None),
            games: Mutex::new(HashMap::new()),
            reply: Mutex::new(None),
        }))
    }

    /// The `[lichess]` section it was made with.
    pub fn config(&self) -> &LichessConfig {
        &self.config
    }

    /// Notes where a tool was used, for the announcements that follow.
    pub fn remember(&self, target: ReplyTarget) {
        if self.config.reply_to == LichessReply::Last {
            *lock(&self.reply) = Some(target);
        }
    }

    /// Where announcements go: the last conversation, else the owner's
    /// direct messages.
    pub fn reply_target(&self) -> ReplyTarget {
        lock(&self.reply).clone().unwrap_or_else(|| ReplyTarget {
            principal: self.directory.owner_principal("owner", Locale::En),
            audience: 1,
            origin: None,
        })
    }

    /// The account behind the token when it is a BOT account; otherwise the
    /// error that says how to get one.
    pub async fn bot_account(&self) -> Result<Account, LichessError> {
        if !self.config.enabled {
            return Err(LichessError::Disabled);
        }
        if let Some(account) = lock(&self.bot).clone() {
            return Ok(account);
        }
        let account: Account = self.client.get("/api/account").await?;
        if !account.is_bot() {
            return Err(LichessError::NotBot {
                username: account.username,
            });
        }
        *lock(&self.bot) = Some(account.clone());
        Ok(account)
    }

    /// Upgrades the account to a BOT account: irreversible, and only for an
    /// account that has never played.
    pub async fn upgrade(&self) -> Result<String, LichessError> {
        if !self.config.enabled {
            return Err(LichessError::Disabled);
        }
        let account: Account = self.client.get("/api/account").await?;
        if account.is_bot() {
            return Ok(format!("{} is already a BOT account.", account.username));
        }
        self.client.post("/api/bot/account/upgrade", &[]).await?;
        *lock(&self.bot) = None;
        Ok(format!(
            "{} is now a BOT account; it can only play as a bot from now on.",
            account.username
        ))
    }

    /// Accepts a challenge.
    pub async fn accept(&self, id: &str) -> Result<String, LichessError> {
        self.bot_account().await?;
        let id = checked_id(id)?;
        self.client
            .post(&format!("/api/challenge/{id}/accept"), &[])
            .await?;
        Ok(format!(
            "Challenge {id} accepted; the game has the same id."
        ))
    }

    /// Declines a challenge with one of Lichess's reasons.
    pub async fn decline(&self, id: &str, reason: Option<&str>) -> Result<String, LichessError> {
        self.bot_account().await?;
        let id = checked_id(id)?;
        let reason = checked_reason(reason.unwrap_or("generic"))?.to_owned();
        self.client
            .post(
                &format!("/api/challenge/{id}/decline"),
                &[("reason", reason)],
            )
            .await?;
        Ok(format!("Challenge {id} declined."))
    }

    /// Challenges a player.
    pub async fn challenge(&self, request: &ChallengeRequest) -> Result<String, LichessError> {
        self.bot_account().await?;
        request.validate()?;
        let form = request.form();
        self.client
            .post(&format!("/api/challenge/{}", request.username), &form)
            .await?;
        Ok(format!(
            "Challenge sent to {}; a real-time challenge expires after 20 s unless accepted.",
            request.username
        ))
    }

    /// The games in progress, one per line.
    pub async fn games(&self) -> Result<String, LichessError> {
        self.bot_account().await?;
        let playing: Playing = self.client.get("/api/account/playing").await?;
        if playing.now_playing.is_empty() {
            return Ok("No games in progress.".into());
        }
        let lines: Vec<String> = playing
            .now_playing
            .iter()
            .map(|g| {
                format!(
                    "{id}: you play {color} vs {opponent}, {rated} {speed}, {turn}",
                    id = g.game_id,
                    color = g.color,
                    opponent = g.opponent.shown(),
                    rated = if g.rated { "rated" } else { "casual" },
                    speed = g.speed,
                    turn = if g.is_my_turn {
                        "your move"
                    } else {
                        "their move"
                    },
                )
            })
            .collect();
        Ok(lines.join("\n"))
    }

    /// The game's moves, position, clocks and whose turn it is.
    pub async fn state(&self, id: &str) -> Result<String, LichessError> {
        Ok(self.view(id).await?.render())
    }

    /// Plays a move given in SAN or UCI, optionally offering a draw.
    pub async fn play(&self, id: &str, input: &str, draw: bool) -> Result<String, LichessError> {
        let view = self.view(id).await?;
        if !view.state.ongoing() {
            return Err(LichessError::Invalid(format!("game {id} is over")));
        }
        if !view.my_turn() {
            return Err(LichessError::Invalid(format!(
                "it is not your move in game {id}; wait for the opponent"
            )));
        }
        let (uci, san) = view.replay.parse(input)?;
        let offer = if draw { "?offeringDraw=true" } else { "" };
        self.client
            .post(
                &format!("/api/bot/game/{}/move/{uci}{offer}", view.id()),
                &[],
            )
            .await?;
        Ok(format!("Played {san} ({uci}) in game {}.", view.id()))
    }

    /// Resigns a game.
    pub async fn resign(&self, id: &str) -> Result<String, LichessError> {
        self.bot_account().await?;
        let id = checked_id(id)?;
        self.client
            .post(&format!("/api/bot/game/{id}/resign"), &[])
            .await?;
        Ok(format!("Resigned game {id}."))
    }

    /// Offers or accepts a draw (`accept`), or declines the opponent's offer.
    pub async fn draw(&self, id: &str, accept: bool) -> Result<String, LichessError> {
        self.bot_account().await?;
        let id = checked_id(id)?;
        let answer = if accept { "yes" } else { "no" };
        self.client
            .post(&format!("/api/bot/game/{id}/draw/{answer}"), &[])
            .await?;
        Ok(if accept {
            format!("Draw offered or accepted in game {id}.")
        } else {
            format!("Draw offer declined in game {id}.")
        })
    }

    /// Writes in the player or spectator chat of a game.
    pub async fn chat(
        &self,
        id: &str,
        text: &str,
        spectators: bool,
    ) -> Result<String, LichessError> {
        self.bot_account().await?;
        let id = checked_id(id)?;
        let text = text.trim();
        if text.is_empty() || text.chars().count() > MAX_CHAT {
            return Err(LichessError::Invalid(format!(
                "the message must have 1 to {MAX_CHAT} characters"
            )));
        }
        let room = if spectators { "spectator" } else { "player" };
        self.client
            .post(
                &format!("/api/bot/game/{id}/chat"),
                &[("room", room.to_owned()), ("text", text.to_owned())],
            )
            .await?;
        Ok(format!("Written in the {room} chat of game {id}."))
    }

    /// The game as last streamed, or read from its stream now.
    pub(crate) async fn view(&self, id: &str) -> Result<GameView, LichessError> {
        let account = self.bot_account().await?;
        let id = checked_id(id)?;
        if let Some(view) = lock(&self.games).get(id).cloned() {
            return Ok(view);
        }
        let mut stream = self
            .client
            .stream(&format!("/api/bot/game/stream/{id}"))
            .await?;
        while let Some(event) = stream.next::<GameEvent>().await {
            if let GameEvent::GameFull(full) = event? {
                let state = full.state.clone();
                return GameView::new(*full, state, &account.id);
            }
        }
        Err(LichessError::NotFound(format!("game {id}")))
    }

    /// Keeps the latest view of a streamed game.
    pub(crate) fn store(&self, view: GameView) {
        lock(&self.games).insert(view.id().to_owned(), view);
    }

    /// Forgets a game that ended.
    pub(crate) fn forget(&self, id: &str) {
        lock(&self.games).remove(id);
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|e| e.into_inner())
}
