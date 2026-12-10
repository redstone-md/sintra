//! Server-sent events shared by both wire formats: reading the stream with an
//! idle timeout and assembling a completion from its fragments.

use crate::domain::error::ProviderError;
use crate::domain::message::ToolCall;
use crate::domain::provider::{OnDelta, Usage};
use crate::infrastructure::http::Reply;
use crate::infrastructure::wire::{decode_tool_name, parse_arguments};
use eventsource_stream::Eventsource;
use futures_util::StreamExt;
use std::time::Duration;

/// Whether the stream should go on after an event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Flow {
    /// Read the next event.
    Continue,
    /// The provider marked the end of the completion.
    Done,
}

/// A tool call whose arguments arrive in fragments.
#[derive(Debug, Default)]
struct PartialCall {
    /// The provider's index of the call (OpenAI) or content block (Anthropic).
    index: u64,
    id: String,
    name: String,
    arguments: String,
}

/// Fragments of one completion collected so far.
pub(crate) struct StreamState<'a> {
    on_delta: &'a OnDelta<'a>,
    text: String,
    calls: Vec<PartialCall>,
    pub(crate) model: Option<String>,
    pub(crate) input_tokens: Option<u32>,
    pub(crate) output_tokens: Option<u32>,
    /// The provider said why generation stopped, so a close without the end
    /// marker still means a whole answer.
    pub(crate) finished: bool,
}

impl<'a> StreamState<'a> {
    pub(crate) fn new(on_delta: &'a OnDelta<'a>) -> Self {
        Self {
            on_delta,
            text: String::new(),
            calls: Vec::new(),
            model: None,
            input_tokens: None,
            output_tokens: None,
            finished: false,
        }
    }

    /// Appends generated text and hands it on at once.
    pub(crate) fn push_text(&mut self, text: &str) {
        if !text.is_empty() {
            self.text.push_str(text);
            (self.on_delta)(text);
        }
    }

    /// Adds to the call at `index`, starting it on first sight. Ids and names
    /// arrive once; arguments arrive as JSON text in pieces.
    pub(crate) fn push_call(&mut self, index: u64, id: &str, name: &str, arguments: &str) {
        let position = match self.calls.iter().position(|c| c.index == index) {
            Some(position) => position,
            None => {
                self.calls.push(PartialCall {
                    index,
                    ..PartialCall::default()
                });
                self.calls.len() - 1
            }
        };
        let call = &mut self.calls[position];
        if call.id.is_empty() {
            call.id.push_str(id);
        }
        if call.name.is_empty() {
            call.name.push_str(name);
        }
        call.arguments.push_str(arguments);
    }

    /// The completion, or an error when the stream stopped mid-answer.
    pub(crate) fn finish(self, marker: bool) -> Result<Reply, ProviderError> {
        if marker || self.finished {
            Ok(self.into_reply())
        } else {
            Err(ProviderError::Unavailable("stream ended early".into()))
        }
    }

    fn into_reply(self) -> Reply {
        let usage = match (self.input_tokens, self.output_tokens) {
            (None, None) => None,
            (input, output) => Some(Usage {
                input_tokens: input.unwrap_or(0),
                output_tokens: output.unwrap_or(0),
            }),
        };
        Reply {
            text: self.text,
            tool_calls: self
                .calls
                .into_iter()
                .filter(|call| !call.name.is_empty())
                .map(|call| ToolCall {
                    id: call.id,
                    name: decode_tool_name(&call.name),
                    arguments: parse_arguments(&call.arguments),
                })
                .collect(),
            model: self.model,
            usage,
        }
    }
}

/// Reads events until `handle` reports the end or the server closes the
/// stream; returns whether the end marker came. A pause longer than `idle`
/// between events or a broken connection fails as
/// [`ProviderError::Unavailable`].
pub(crate) async fn drive(
    response: reqwest::Response,
    idle: Duration,
    mut handle: impl FnMut(&str, &str) -> Result<Flow, ProviderError>,
) -> Result<bool, ProviderError> {
    let mut events = response.bytes_stream().eventsource();
    loop {
        let next = tokio::time::timeout(idle, events.next())
            .await
            .map_err(|_| {
                ProviderError::Unavailable(format!("stream idle for {}s", idle.as_secs()))
            })?;
        let event = match next {
            Some(Ok(event)) => event,
            Some(Err(error)) => {
                return Err(ProviderError::Unavailable(format!("stream broke: {error}")));
            }
            None => return Ok(false),
        };
        if handle(&event.event, &event.data)? == Flow::Done {
            return Ok(true);
        }
    }
}
