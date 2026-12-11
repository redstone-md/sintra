//! Follows one game's stream: keeps its latest state for `lichess.state`
//! and `lichess.move`, starts a turn when it is Sintra's move, and passes
//! on what the opponent writes in the chat.

use crate::application::note;
use crate::application::runner::{LichessRunner, lock};
use crate::domain::error::LichessError;
use crate::domain::game::GameEvent;
use crate::domain::view::GameView;
use std::sync::Arc;

/// Reconnections of a game stream before the game is left to the next
/// `gameStart` of the event stream.
const MAX_RECONNECTS: usize = 8;

impl LichessRunner {
    /// Streams the game `id` of account `me` until it ends.
    pub(crate) async fn play_game(self: Arc<Self>, id: String, me: String) {
        let mut backoff = Self::backoff();
        for _ in 0..MAX_RECONNECTS {
            match self.stream_game(&id, &me).await {
                Ok(true) => break,
                Ok(false) => {}
                Err(error @ (LichessError::NotFound(_) | LichessError::Invalid(_))) => {
                    tracing::info!(game = %id, %error, "lichess game not followed");
                    break;
                }
                Err(error) => tracing::info!(game = %id, %error, "lichess game stream lost"),
            }
            let pause = backoff.next().unwrap_or_default();
            tokio::time::sleep(pause).await;
        }
        self.lichess.forget(&id);
        lock(&self.following).remove(&id);
    }

    /// Reads the stream until it ends; `true` when the game is over.
    async fn stream_game(&self, id: &str, me: &str) -> Result<bool, LichessError> {
        let mut stream = self
            .lichess
            .client
            .stream(&format!("/api/bot/game/stream/{id}"))
            .await?;
        let mut view: Option<GameView> = None;
        while let Some(event) = stream.next::<GameEvent>().await {
            let next = match event? {
                GameEvent::GameFull(full) => {
                    let state = full.state.clone();
                    GameView::new(*full, state, me)?
                }
                GameEvent::GameState(state) => {
                    let Some(current) = view.take() else { continue };
                    GameView::new(current.full, state, me)?
                }
                GameEvent::ChatLine(line) => {
                    let opponent = view.as_ref().map(|v| v.opponent().clone());
                    let from_opponent = opponent.as_ref().is_some_and(|o| o.is(&line.username));
                    if from_opponent && line.room == "player" {
                        let name = opponent.map(|o| o.shown()).unwrap_or_default();
                        self.start(note::chat(id, &name, &line)).await;
                    }
                    continue;
                }
                GameEvent::Other => continue,
            };
            self.lichess.store(next.clone());
            if !next.state.ongoing() {
                return Ok(true);
            }
            if next.my_turn() && self.first_announcement(id, next.state.plies()) {
                self.start(note::your_move(&next)).await;
            }
            view = Some(next);
        }
        Ok(false)
    }

    /// Whether the position after `plies` half-moves is announced for the
    /// first time; a reconnected stream repeats the position.
    fn first_announcement(&self, id: &str, plies: usize) -> bool {
        let mut announced = lock(&self.announced);
        if announced.get(id) == Some(&plies) {
            return false;
        }
        announced.insert(id.to_owned(), plies);
        true
    }
}
