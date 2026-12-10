//! The port every LLM backend implements.

use crate::domain::error::ProviderError;
use crate::domain::message::{Message, ToolCall, ToolSpec};
use async_trait::async_trait;

/// A completion request, independent of the provider's wire format.
#[derive(Debug, Clone, Default)]
pub struct CompletionRequest {
    /// Conversation so far, system prompt first.
    pub messages: Vec<Message>,
    /// Tools the principal may use in this turn, already filtered by the ACL.
    pub tools: Vec<ToolSpec>,
    /// Upper bound on generated tokens; voice replies use a small value.
    pub max_tokens: u32,
    /// Offer the tools but forbid calling them, to force a text answer. The tool
    /// definitions stay because providers reject tool history without them.
    pub forbid_tool_calls: bool,
    /// Names the stable prompt prefix so providers that route by it
    /// (OpenAI's `prompt_cache_key`) reuse their cache; `None` sends nothing.
    pub cache_key: Option<String>,
}

/// Tokens billed for one completion.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize)]
pub struct Usage {
    /// Prompt tokens.
    pub input_tokens: u32,
    /// Generated tokens.
    pub output_tokens: u32,
}

impl Usage {
    /// Sums two optional counts; `None` only when both are missing.
    pub fn add(total: Option<Usage>, more: Option<Usage>) -> Option<Usage> {
        match (total, more) {
            (Some(a), Some(b)) => Some(Usage {
                input_tokens: a.input_tokens.saturating_add(b.input_tokens),
                output_tokens: a.output_tokens.saturating_add(b.output_tokens),
            }),
            (a, b) => a.or(b),
        }
    }
}

/// The model's answer.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Completion {
    /// Generated text.
    pub text: String,
    /// Tool calls to run before the next completion.
    pub tool_calls: Vec<ToolCall>,
    /// Name of the provider that answered, for logs and metrics.
    pub provider: String,
    /// Model that answered, as the provider reports it.
    pub model: String,
    /// Token counts, when the provider reports them.
    pub usage: Option<Usage>,
    /// The model wrote tool-call markup that could not be read as a call; it
    /// was taken out of `text`.
    pub malformed_tool_markup: bool,
}

/// Receives generated text as it arrives, one fragment per call.
pub type OnDelta<'a> = dyn Fn(&str) + Send + Sync + 'a;

/// Finds provider keys by name; implemented over the environment and the
/// secrets file, and read on every request so a new key applies at once.
pub trait KeyLookup: Send + Sync {
    /// The key, or `None` when it is not set.
    fn key(&self, name: &str) -> Option<String>;
}

/// An LLM backend.
#[async_trait]
pub trait Provider: Send + Sync {
    /// Short name from the config, such as `nim` or `groq`.
    fn name(&self) -> &str;

    /// Configured model id; with the name it keys the chain's cooldowns.
    fn model(&self) -> &str {
        ""
    }

    /// Runs one completion.
    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError>;

    /// Runs one completion and passes text to `on_delta` as it is generated.
    /// The returned completion holds the whole text, tool calls and usage.
    /// Backends without streaming deliver the text in one piece.
    async fn stream(
        &self,
        request: &CompletionRequest,
        on_delta: &OnDelta<'_>,
    ) -> Result<Completion, ProviderError> {
        let completion = self.complete(request).await?;
        if !completion.text.is_empty() {
            on_delta(&completion.text);
        }
        Ok(completion)
    }
}
