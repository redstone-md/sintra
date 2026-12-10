//! A person's latest messages across conversations, and the storage port
//! that finds them.

use async_trait::async_trait;
use sintra_shared::{DomainError, PrincipalId};

/// Who wrote a logged message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker {
    /// The person.
    Person,
    /// The assistant, answering them.
    Assistant,
}

impl Speaker {
    /// The stored name.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Assistant => "assistant",
        }
    }

    /// Parses a stored name; anything unknown counts as the assistant.
    pub fn parse(name: &str) -> Self {
        match name {
            "person" => Self::Person,
            _ => Self::Assistant,
        }
    }
}

/// One logged message of a person's conversation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RecentMessage {
    /// The conversation's history key, such as `telegram:42` or
    /// `dashboard:<session>`.
    pub place: String,
    /// Whether it was spoken in a voice room.
    pub voice: bool,
    /// Whether only the person read or heard it.
    pub private: bool,
    /// Who wrote it.
    pub speaker: Speaker,
    /// The text, shortened to [`RecentMessage::MAX_TEXT`].
    pub text: String,
    /// Milliseconds since the Unix epoch.
    pub at: i64,
}

impl RecentMessage {
    /// Longest stored text, in characters: the log feeds a short digest,
    /// not a transcript.
    pub const MAX_TEXT: usize = 300;
}

/// The conversation a turn happens in, which its digest leaves out: that
/// conversation's history is already in the prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Here {
    /// One conversation by history key, such as `discord:123`.
    Conversation(String),
    /// Every conversation whose key starts with `<namespace>:`; the
    /// dashboard and the CLI do not tell their turns which session they
    /// belong to.
    Namespace(String),
}

impl Here {
    /// Whether a message logged at `place` belongs here.
    pub fn contains(&self, place: &str) -> bool {
        match self {
            Self::Conversation(key) => place == key,
            Self::Namespace(namespace) => place
                .strip_prefix(namespace.as_str())
                .is_some_and(|rest| rest.starts_with(':')),
        }
    }
}

/// Messages by person, kept for a bounded time.
#[async_trait]
pub trait RecentLog: Send + Sync {
    /// Logs messages of `person`, and drops every message logged before
    /// `expire_before` (milliseconds since the Unix epoch).
    async fn append(
        &self,
        person: &PrincipalId,
        messages: &[RecentMessage],
        expire_before: i64,
    ) -> Result<(), DomainError>;

    /// The newest `limit` messages of `person` logged at or after `since`
    /// outside `here`, newest first.
    async fn recent(
        &self,
        person: &PrincipalId,
        here: &Here,
        since: i64,
        limit: usize,
    ) -> Result<Vec<RecentMessage>, DomainError>;

    /// Forgets the messages of one conversation, as `/clear` does.
    async fn forget_place(&self, place: &str) -> Result<(), DomainError>;
}
