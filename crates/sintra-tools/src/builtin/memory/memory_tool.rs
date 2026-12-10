//! `memory.remember`, `memory.recall`, `memory.forget` and `memory.list`.

use crate::builtin::common::args;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_memory::{FactSource, MemoryService, Selector, render};
use sintra_shared::DomainError;
use std::sync::Arc;

/// Facts `memory.recall` returns by default.
const RECALL_LIMIT: i64 = 5;

/// Which memory tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum MemoryKind {
    /// `memory.remember`.
    Remember,
    /// `memory.recall`.
    Recall,
    /// `memory.forget`.
    Forget,
    /// `memory.list`.
    List,
}

impl MemoryKind {
    fn name(self) -> &'static str {
        match self {
            Self::Remember => "memory.remember",
            Self::Recall => "memory.recall",
            Self::Forget => "memory.forget",
            Self::List => "memory.list",
        }
    }
}

/// One memory tool over the shared service.
pub(crate) struct MemoryTool {
    kind: MemoryKind,
    memory: Arc<MemoryService>,
}

impl MemoryTool {
    /// Creates the tool.
    pub(crate) fn new(kind: MemoryKind, memory: Arc<MemoryService>) -> Self {
        Self { kind, memory }
    }

    async fn run(&self, ctx: &ToolContext, args: &Value) -> Result<String, DomainError> {
        let (person, locale) = (&ctx.principal.id, ctx.principal.locale);
        match self.kind {
            MemoryKind::Remember => {
                let source = match args.get("inferred").and_then(Value::as_bool) {
                    Some(true) => FactSource::Inferred,
                    _ => FactSource::Explicit,
                };
                let text = args::text(args, "text")?;
                let key = args::optional_text(args, "key");
                let result = self.memory.remember(person, text, key, source).await?;
                Ok(render::remembered(&result, locale))
            }
            MemoryKind::Recall => {
                let query = args::text(args, "query")?;
                let limit = args::clamped(args, "limit", 1, 20).unwrap_or(RECALL_LIMIT);
                let found = self
                    .memory
                    .recall(person, query, usize::try_from(limit).unwrap_or(5))
                    .await?;
                Ok(render::facts(&found, locale))
            }
            MemoryKind::Forget => {
                let selector = selector(args)?;
                let text = self.memory.forget(person, &selector).await?;
                Ok(render::forgotten(&text, locale))
            }
            MemoryKind::List => {
                let facts = self.memory.list(person).await?;
                let profile = self.memory.profile(person).await?;
                Ok(format!(
                    "{}\n\n{}",
                    render::profile(&profile, locale),
                    render::facts(&facts, locale)
                ))
            }
        }
    }

    fn description(&self) -> String {
        match self.kind {
            MemoryKind::Remember => {
                let when = if self.memory.settings().memory().auto_remember {
                    "when the user asks you to (\"запомни...\", \"remember that...\") or states \
                     a stable fact or preference about themselves (then set inferred)"
                } else {
                    "only when the user explicitly asks you to (\"запомни...\", \"remember \
                     that...\")"
                };
                format!(
                    "Remember a fact about the user for future conversations, {when}. Write a \
                     short statement in the user's language (\"Аллергия на орехи\"). Give a key \
                     for one-per-person facts, such as birthday, name or likes; a repeated key \
                     replaces the old fact. Profile keys take the bare value as text: \
                     home_city (the user's city, the default for weather), timezone (IANA \
                     name), call_me (name to use). Never store passwords, keys, codes or \
                     payment data. Not for notes or to-do items: use note.add or list.add."
                )
            }
            MemoryKind::Recall => "Search what you remember about the user, best matches \
                                   first, when the notes in the prompt are not enough."
                .into(),
            MemoryKind::Forget => "Forget something you remember about the user (\"забудь...\"): \
                                   by its number from memory.list, its key, or words of it."
                .into(),
            MemoryKind::List => "Show everything you remember about the user: profile and \
                                 numbered facts (\"что ты обо мне знаешь?\")."
                .into(),
        }
    }
}

/// What a forget request names: a number, a key or words.
fn selector(args: &Value) -> Result<Selector, DomainError> {
    if let Some(number) = args.get("number").and_then(Value::as_u64) {
        return Ok(Selector::Number(usize::try_from(number).unwrap_or(0)));
    }
    if let Some(key) = args::optional_text(args, "key") {
        return Ok(Selector::Key(key.to_owned()));
    }
    args::optional_text(args, "text")
        .map(|text| Selector::Query(text.to_owned()))
        .ok_or_else(|| DomainError::invalid("give the fact's number, key or words"))
}

#[async_trait]
impl Tool for MemoryTool {
    fn spec(&self) -> ToolSpec {
        let parameters = match self.kind {
            MemoryKind::Remember => json!({
                "type": "object",
                "properties": {
                    "text": { "type": "string", "description": "The fact, or a profile value" },
                    "key": { "type": "string", "description": "Optional key, such as birthday or home_city" },
                    "inferred": { "type": "boolean", "description": "True when the user did not ask to remember it" }
                },
                "required": ["text"],
                "additionalProperties": false
            }),
            MemoryKind::Recall => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string" },
                    "limit": { "type": "integer", "minimum": 1, "maximum": 20 }
                },
                "required": ["query"],
                "additionalProperties": false
            }),
            MemoryKind::Forget => json!({
                "type": "object",
                "properties": {
                    "number": { "type": "integer", "minimum": 1 },
                    "key": { "type": "string" },
                    "text": { "type": "string" }
                },
                "additionalProperties": false
            }),
            MemoryKind::List => {
                json!({ "type": "object", "properties": {}, "additionalProperties": false })
            }
        };
        ToolSpec {
            name: self.kind.name().into(),
            description: self.description(),
            parameters,
        }
    }

    fn capability(&self) -> &str {
        self.kind.name()
    }

    fn risk(&self) -> Risk {
        match self.kind {
            MemoryKind::Recall | MemoryKind::List => Risk::Read,
            MemoryKind::Remember | MemoryKind::Forget => Risk::Act,
        }
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        Ok(ToolOutput {
            content: self.run(ctx, &args).await?,
            tainted: false,
        })
    }
}
