//! Asking the chain for one completion, and asking again once when the model
//! wrote a tool call the provider could not deliver.

use crate::domain::events::{AgentEvent, AgentObserver};
use sintra_llm::{Completion, CompletionRequest, Message, ProviderChain, ProviderError, Role};

/// Sent with the repeated request only, never stored: the model must not see
/// its broken markup, or it starts talking about a "format error".
const MARKUP_CORRECTION: &str = "\
Your previous tool call did not come through. Call the tool again through \
the API's function-calling interface, or answer in plain text. Do not \
mention this to the user.";

/// Runs one completion, streaming text to `observer` when there is one.
pub(crate) async fn complete(
    chain: &ProviderChain,
    request: &CompletionRequest,
    observer: Option<&dyn AgentObserver>,
) -> Result<Completion, ProviderError> {
    match observer {
        None => chain.complete(request).await,
        Some(observer) => {
            let on_delta = |text: &str| {
                observer.on_event(AgentEvent::TextDelta {
                    text: text.to_owned(),
                });
            };
            chain.stream(request, &on_delta).await
        }
    }
}

/// One corrective retry per turn for tool-call markup that could not be read.
#[derive(Debug, Default)]
pub(crate) struct MarkupRetry {
    used: bool,
    due: bool,
}

impl MarkupRetry {
    /// Whether `completion` should be asked for again instead of used: it
    /// carried unreadable markup and nothing to run, and no retry was spent.
    pub(crate) fn wanted(&mut self, completion: &Completion) -> bool {
        if self.used || !completion.malformed_tool_markup || !completion.tool_calls.is_empty() {
            return false;
        }
        tracing::warn!(
            provider = %completion.provider,
            "unreadable tool-call markup, asking the model again"
        );
        self.used = true;
        self.due = true;
        true
    }

    /// Adds the correction to the request after a retry was wanted.
    pub(crate) fn apply(&mut self, messages: &mut Vec<Message>) {
        if std::mem::take(&mut self.due) {
            messages.push(Message::text(Role::System, MARKUP_CORRECTION));
        }
    }
}
