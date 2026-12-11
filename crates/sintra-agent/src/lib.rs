//! The agent loop.
//!
//! One turn sends the conversation and the tools the principal may use to the
//! LLM chain, runs the tool calls the model asks for through the ACL, and repeats
//! until the model answers in text. [`Agent::run_observed`] streams the turn as
//! [`AgentEvent`]s and
//! [`Agent::run_until_cancelled`] stops one on a `CancellationToken`. The
//! history a turn carries is sized from the answering model's context window;
//! older messages are folded into a summary note, in the background after a
//! turn ([`Agent::compact_later`]) or, past the budget, before one. History
//! between turns is kept by a [`HistoryStore`]: in memory ([`SessionStore`])
//! or in SQLite ([`SqliteHistory`]). A [`TurnContext`], such as the speaker's
//! long-term memory or their recent messages in other conversations, adds a
//! per-turn block to the system prompt.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::agent::{Agent, AgentOptions};
pub use application::sessions::SessionStore;
pub use domain::MAX_MESSAGE_CHARS;
pub use domain::budget::{ContextOptions, HistoryBudget, ModelLimits, ModelLimitsSource};
pub use domain::conversation_state::ConversationState;
pub use domain::error::TurnError;
pub use domain::events::{AgentEvent, AgentObserver};
pub use domain::history::{
    HistoryError, HistoryStore, record_interrupted, record_quick_command, trim_history,
};
pub use domain::prompt_section::PromptSection;
pub use domain::reply::{AgentReply, Step, StepStatus};
pub use domain::spoken::SpokenRequest;
pub use domain::turn_context::TurnContext;
pub use infrastructure::sqlite_history::SqliteHistory;
pub use infrastructure::sqlite_jobs::SqliteJobs;
pub use infrastructure::sqlite_memory::SqliteMemory;
pub use infrastructure::sqlite_recent::SqliteRecent;
pub use infrastructure::sqlite_state::SqliteState;
pub use infrastructure::sqlite_watches::SqliteWatches;
