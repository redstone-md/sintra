//! Keeps a conversation within the model's window: a rolling summary of older
//! messages, and an emergency trim when a provider still reports an overflow.

use crate::application::prompt::{SUMMARY_HEADER, SUMMARY_PROMPT};
use crate::domain::budget::HistoryBudget;
use sintra_llm::{CompletionRequest, Message, ProviderChain, Role, Usage};

/// Longest transcript sent for summarizing, in characters; the newest part
/// is kept because it matters most.
const MAX_TRANSCRIPT_CHARS: usize = 24_000;
/// Upper bound on the summary's length, in tokens.
const SUMMARY_MAX_TOKENS: u32 = 900;

/// Folds older history into one system note at the start of the history.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Compactor {
    keep_messages: usize,
}

/// A summary of the history up to `split`, ready to take its place.
pub(crate) struct Folded {
    /// Messages the note replaces, counted from the start.
    pub(crate) split: usize,
    /// The summary note.
    pub(crate) note: Message,
    /// Tokens the summary cost.
    pub(crate) usage: Option<Usage>,
}

impl Compactor {
    pub(crate) fn new(keep_messages: usize) -> Self {
        Self { keep_messages }
    }

    /// Summarizes older messages before a turn when the history is over the
    /// hard budget, and returns the tokens that cost. On failure the history
    /// stays as it was: the store's message limit still bounds it.
    pub(crate) async fn summarize(
        &self,
        chain: &ProviderChain,
        history: &mut Vec<Message>,
        budget: &HistoryBudget,
    ) -> Option<Usage> {
        if !budget.over_hard(history) {
            return None;
        }
        let folded = self.fold(chain, history).await?;
        history.splice(..folded.split, [folded.note]);
        folded.usage
    }

    /// Asks the model for a summary of all but the latest messages of
    /// `history`; `None` when there is too little to fold or it failed.
    pub(crate) async fn fold(&self, chain: &ProviderChain, history: &[Message]) -> Option<Folded> {
        let split = user_boundary(history, history.len().saturating_sub(self.keep_messages));
        let has_note = history.first().is_some_and(|m| m.role == Role::System);
        if split <= usize::from(has_note) {
            return None;
        }
        let request = CompletionRequest {
            messages: vec![
                Message::text(Role::System, SUMMARY_PROMPT),
                Message::text(Role::User, transcript(&history[..split])),
            ],
            max_tokens: SUMMARY_MAX_TOKENS,
            ..CompletionRequest::default()
        };
        match chain.complete(&request).await {
            Ok(summary) if !summary.text.trim().is_empty() => Some(Folded {
                split,
                note: Message::text(
                    Role::System,
                    format!("{SUMMARY_HEADER}\n{}", summary.text.trim()),
                ),
                usage: summary.usage,
            }),
            Ok(_) => None,
            Err(error) => {
                tracing::warn!(kind = error.kind(), "cannot summarize the history");
                None
            }
        }
    }

    /// Drops the older half of the history after the summary note, starting
    /// the rest at a user message. Returns whether anything was dropped.
    pub(crate) fn emergency_trim(history: &mut Vec<Message>) -> bool {
        let note = usize::from(history.first().is_some_and(|m| m.role == Role::System));
        let body = history.len() - note;
        if body == 0 {
            return false;
        }
        let cut = user_boundary(history, note + body.div_ceil(2));
        history.drain(note..cut);
        true
    }
}

/// The first user message at or after `from`, or the end, so the kept part
/// never starts with a tool result cut off from its call.
fn user_boundary(history: &[Message], from: usize) -> usize {
    (from..history.len())
        .find(|&i| history[i].role == Role::User)
        .unwrap_or(history.len())
}

/// The conversation as plain lines. Tool results are left out: they may carry
/// untrusted text, and the assistant's replies already say what mattered.
fn transcript(messages: &[Message]) -> String {
    let lines: Vec<String> = messages
        .iter()
        .filter_map(|m| match m.role {
            Role::System => Some(format!("Earlier summary: {}", m.content)),
            Role::User => Some(format!("User: {}", m.content)),
            Role::Assistant if m.tool_calls.is_empty() => Some(format!("Assistant: {}", m.content)),
            Role::Assistant => {
                let names: Vec<&str> = m.tool_calls.iter().map(|c| c.name.as_str()).collect();
                Some(format!(
                    "Assistant: {} [used {}]",
                    m.content,
                    names.join(", ")
                ))
            }
            Role::Tool => None,
        })
        .collect();
    let text = lines.join("\n");
    let chars = text.chars().count();
    if chars <= MAX_TRANSCRIPT_CHARS {
        return text;
    }
    let tail: String = text.chars().skip(chars - MAX_TRANSCRIPT_CHARS).collect();
    format!("[earlier lines omitted]\n{tail}")
}
