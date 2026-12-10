//! What a turn reports while it runs, for streaming replies and progress.

use crate::domain::reply::{AgentReply, StepStatus};
use serde::Serialize;
use sintra_llm::Usage;

/// One thing that happened during a turn, in order.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AgentEvent {
    /// Generated text; the deltas of one turn joined give every text the
    /// model wrote, including text before tool calls.
    TextDelta {
        /// The fragment.
        text: String,
    },
    /// A tool call is about to run.
    ToolStart {
        /// Tool name, such as `time.now`.
        name: String,
    },
    /// A tool call ended.
    ToolEnd {
        /// Tool name.
        name: String,
        /// How it ended.
        status: StepStatus,
    },
    /// Tokens of one completion, when the provider reports them.
    Usage {
        /// The counts.
        usage: Usage,
    },
    /// The turn finished with this reply, the same one `run` returns.
    Done {
        /// The reply.
        reply: AgentReply,
    },
}

/// Receives the events of a turn. Implemented for closures and for Tokio
/// unbounded senders, so callers pick a callback or a channel.
pub trait AgentObserver: Send + Sync {
    /// Called for each event; must not block, because the turn waits for it.
    fn on_event(&self, event: AgentEvent);
}

impl<F: Fn(AgentEvent) + Send + Sync> AgentObserver for F {
    fn on_event(&self, event: AgentEvent) {
        self(event);
    }
}

impl AgentObserver for tokio::sync::mpsc::UnboundedSender<AgentEvent> {
    fn on_event(&self, event: AgentEvent) {
        // A receiver that went away only stops listening; the turn goes on.
        let _ = self.send(event);
    }
}
