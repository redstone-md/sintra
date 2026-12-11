//! What the Lichess module needs from the rest of Sintra.

use async_trait::async_trait;
use sintra_identity::Principal;
use sintra_shared::{DomainError, Origin};

/// Where Lichess news is answered: the conversation and person of the
/// last `lichess.*` call, or the owner's direct messages.
#[derive(Debug, Clone)]
pub struct ReplyTarget {
    /// Who the turn runs as.
    pub principal: Principal,
    /// People who will read or hear the answer.
    pub audience: usize,
    /// The conversation; `None` sends the answer to the principal's
    /// direct messages.
    pub origin: Option<Origin>,
}

/// An agent turn started by a Lichess event: a challenge, the opponent's
/// move, a chat line or the end of a game.
#[derive(Debug, Clone)]
pub struct GameTurn {
    /// Where to answer and as whom.
    pub target: ReplyTarget,
    /// The note the agent answers; nobody wrote it.
    pub note: String,
}

/// Starts turns the way watches do: queued after the conversation's current
/// turn, spoken in a voice room.
#[async_trait]
pub trait GameTurns: Send + Sync {
    /// Queues the turn; it runs later, so this returns quickly.
    async fn start(&self, turn: GameTurn) -> Result<(), DomainError>;
}
