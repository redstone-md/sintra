//! Recording tools: `recording.start`, `recording.stop` and `recording.play`
//! in the caller's voice channel, and `recording.list`.

mod kind;

use super::common::args::optional_text;
use crate::application::registry::ToolRegistry;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use kind::Kind;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_recording::RecordingLibrary;
use sintra_shared::{DomainError, Locale};
use sintra_voice::{RecordAction, VoiceCommand, VoiceControl};
use std::sync::Arc;

/// Recordings `recording.list` returns.
const LIST_LIMIT: usize = 20;

/// One recording tool.
struct RecordingTool {
    kind: Kind,
    library: RecordingLibrary,
    control: Arc<dyn VoiceControl>,
}

impl RecordingTool {
    async fn run(&self, ctx: &ToolContext, args: &Value) -> Result<Value, DomainError> {
        let action = match self.kind {
            Kind::List => return Ok(self.list()),
            Kind::Start => RecordAction::Start,
            Kind::Stop => RecordAction::Stop,
            Kind::Play => RecordAction::Play {
                recording: optional_text(args, "recording").map(str::to_owned),
                layer: optional_text(args, "layer").map(str::to_owned),
            },
        };
        let origin = ctx.origin.as_ref().ok_or_else(|| {
            DomainError::invalid("recordings work only from a Discord chat or voice channel")
        })?;
        let report = self
            .control
            .execute(origin, VoiceCommand::Record(action))
            .await?;
        Ok(json!({ "result": report.text(Locale::En) }))
    }

    /// What the model sees of recordings: who and when, never file paths.
    fn list(&self) -> Value {
        let recordings: Vec<Value> = self
            .library
            .list()
            .iter()
            .take(LIST_LIMIT)
            .enumerate()
            .map(|(i, m)| {
                json!({
                    "number": i + 1,
                    "id": m.id,
                    "room": m.room.name,
                    "started_at": m.started_at.to_string(),
                    "minutes": m.duration_ms as f64 / 60_000.0,
                    "status": m.status,
                    "layers": m.layers.iter().map(|l| json!({ "id": l.id, "label": l.label })).collect::<Vec<_>>(),
                })
            })
            .collect();
        Value::Array(recordings)
    }
}

#[async_trait]
impl Tool for RecordingTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: self.kind.name().into(),
            description: self.kind.description().into(),
            parameters: self.kind.parameters(),
        }
    }

    fn capability(&self) -> &str {
        self.kind.name()
    }

    fn risk(&self) -> Risk {
        match self.kind {
            Kind::List => Risk::Read,
            Kind::Start | Kind::Stop | Kind::Play => Risk::Act,
        }
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let content = self.run(ctx, &args).await?;
        Ok(ToolOutput {
            content: content.to_string(),
            // Speaker labels are Discord display names, chosen by others.
            tainted: self.kind == Kind::List,
        })
    }
}

/// Registers the recording tools, which act in the voice rooms `control`
/// runs.
pub fn register_recording(
    registry: &mut ToolRegistry,
    library: RecordingLibrary,
    control: Arc<dyn VoiceControl>,
) {
    for kind in Kind::ALL {
        registry.register(Arc::new(RecordingTool {
            kind,
            library: library.clone(),
            control: control.clone(),
        }));
    }
}
