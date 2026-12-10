//! Soundpad tools: `sound.play` in the caller's voice channel, and
//! `sound.list`, `sound.search` and `sound.fetch` over the soundpad.

mod kind;

use super::common::args::{clamped, optional_text, text, texts};
use crate::application::registry::ToolRegistry;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use kind::Kind;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::{DomainError, Locale};
use sintra_soundpad::{FetchRequest, SoundEntry, SoundFetcher, Target};
use sintra_voice::{VoiceCommand, VoiceControl};
use std::sync::Arc;
use std::time::Duration;

/// Most results of each kind a search returns.
const SEARCH_LIMIT: usize = 8;
/// Latest start of a clip, in seconds: an hour into a video.
const MAX_START: i64 = 3600;

/// One soundpad tool.
struct SoundTool {
    kind: Kind,
    fetcher: Arc<SoundFetcher>,
    control: Option<Arc<dyn VoiceControl>>,
}

impl SoundTool {
    async fn run(&self, ctx: &ToolContext, args: &Value) -> Result<Value, DomainError> {
        let pad = self.fetcher.soundpad();
        match self.kind {
            Kind::Play => {
                let control = self.control.as_ref().ok_or_else(|| {
                    DomainError::invalid("sounds play only in a Discord voice channel")
                })?;
                let origin = ctx.origin.as_ref().ok_or_else(|| {
                    DomainError::invalid("sounds play only from a Discord chat or voice channel")
                })?;
                let command = VoiceCommand::Sound {
                    name: text(args, "name")?.to_owned(),
                    over: args.get("over").and_then(Value::as_bool).unwrap_or(true),
                };
                let report = control.execute(origin, command).await?;
                Ok(json!({ "result": report.text(Locale::En) }))
            }
            Kind::List => {
                pad.rescan();
                Ok(Value::Array(pad.list().iter().map(sound_json).collect()))
            }
            Kind::Search => {
                let query = text(args, "query")?;
                let local: Vec<Value> = pad
                    .search(query, SEARCH_LIMIT)
                    .iter()
                    .map(sound_json)
                    .collect();
                let internet = if args.get("internet").and_then(Value::as_bool) == Some(false) {
                    Vec::new()
                } else {
                    self.fetcher.search(query, SEARCH_LIMIT).await
                };
                Ok(json!({ "soundpad": local, "internet": internet }))
            }
            Kind::Fetch => {
                let target = match (optional_text(args, "url"), optional_text(args, "query")) {
                    (Some(url), _) => Target::Url(url.to_owned()),
                    (None, Some(query)) => Target::Query(query.to_owned()),
                    (None, None) => return Err(DomainError::invalid("give a query or a url")),
                };
                let request = FetchRequest {
                    name: optional_text(args, "name").map(str::to_owned),
                    aliases: texts(args, "aliases"),
                    start: Duration::from_secs(
                        clamped(args, "start_seconds", 0, MAX_START).unwrap_or(0) as u64,
                    ),
                    ..FetchRequest::new(target)
                };
                Ok(sound_json(&self.fetcher.fetch(request).await?))
            }
        }
    }
}

/// What the model sees of a sound: names and provenance, not file paths.
fn sound_json(sound: &SoundEntry) -> Value {
    json!({
        "name": sound.name,
        "aliases": sound.aliases,
        "tags": sound.tags,
        "source": sound.source.as_str(),
        "licence": sound.licence,
        "seconds": f64::from(sound.duration_ms) / 1000.0,
    })
}

#[async_trait]
impl Tool for SoundTool {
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
            Kind::List | Kind::Search => Risk::Read,
            Kind::Play | Kind::Fetch => Risk::Act,
        }
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let content = self.run(ctx, &args).await?;
        Ok(ToolOutput {
            content: content.to_string(),
            // Titles, names and licences come from web pages and APIs.
            tainted: !matches!(self.kind, Kind::Play),
        })
    }
}

/// Registers the soundpad tools; `sound.play` only when `control` plays in
/// voice rooms.
pub fn register_sound(
    registry: &mut ToolRegistry,
    fetcher: Arc<SoundFetcher>,
    control: Option<Arc<dyn VoiceControl>>,
) {
    for kind in Kind::ALL {
        if kind == Kind::Play && control.is_none() {
            continue;
        }
        registry.register(Arc::new(SoundTool {
            kind,
            fetcher: fetcher.clone(),
            control: control.clone(),
        }));
    }
}
