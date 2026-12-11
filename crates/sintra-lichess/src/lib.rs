//! Lichess through its official Bot API.
//!
//! An AI may play on Lichess by itself only from a BOT account through the
//! Bot API; playing from a normal account, by browser or otherwise, is
//! computer assistance on a human account and against the site's rules.
//! The tools check the account first and explain the upgrade when it is a
//! normal one. The runner follows the account's event stream and each
//! game's stream, and starts an agent turn when it is Sintra's move, so
//! nobody has to say "I moved".

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::ids::DECLINE_REASONS;
pub use application::runner::LichessRunner;
pub use application::service::Lichess;
pub use domain::challenge::ChallengeRequest;
pub use domain::error::LichessError;
pub use domain::ports::{GameTurn, GameTurns, ReplyTarget};
