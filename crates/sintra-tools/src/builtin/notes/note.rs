//! `note.add`, `note.list` and `note.delete`: short personal notes.

use super::matching::normalize;
use super::store::{Note, PersonalStore};
use crate::builtin::common::args;
use crate::builtin::common::say::phrase;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_llm::ToolSpec;
use sintra_shared::{DomainError, Locale};

/// Longest note.
const MAX_NOTE_CHARS: usize = 1000;

/// Which note tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum NoteKind {
    /// `note.add`.
    Add,
    /// `note.list`.
    List,
    /// `note.delete`.
    Delete,
}

/// One note tool.
pub(crate) struct NoteTool {
    kind: NoteKind,
    store: PersonalStore,
}

impl NoteTool {
    /// Creates the tool over the personal store.
    pub(crate) fn new(kind: NoteKind, store: PersonalStore) -> Self {
        Self { kind, store }
    }

    async fn run(&self, ctx: &ToolContext, args: &Value) -> Result<String, DomainError> {
        let (person, locale) = (&ctx.principal.id, ctx.principal.locale);
        match self.kind {
            NoteKind::Add => {
                let text = args::text(args, "text")?;
                if text.chars().count() > MAX_NOTE_CHARS {
                    return Err(DomainError::invalid("the note is too long"));
                }
                self.store.add_note(person, text).await?;
                Ok(phrase("Note saved.", "Заметка сохранена.")
                    .get(locale)
                    .into())
            }
            NoteKind::List => Ok(render(&self.store.notes(person).await?, locale)),
            NoteKind::Delete => {
                let notes = self.store.notes(person).await?;
                let index = pick(&notes, args)?;
                self.store.remove_note(person, &notes[index].key).await?;
                let done = phrase("Deleted note", "Удалена заметка").get(locale);
                Ok(format!("{done} {}: {}", index + 1, notes[index].text))
            }
        }
    }
}

/// The note a delete names, by its number in `note.list` or by its text.
fn pick(notes: &[Note], args: &Value) -> Result<usize, DomainError> {
    if let Some(number) = args.get("number").and_then(Value::as_u64) {
        return usize::try_from(number)
            .ok()
            .filter(|n| (1..=notes.len()).contains(n))
            .map(|n| n - 1)
            .ok_or_else(|| DomainError::invalid(format!("there is no note {number}")));
    }
    let query = normalize(
        args::optional_text(args, "text")
            .ok_or_else(|| DomainError::invalid("give the note's number or its text"))?,
    );
    let texts: Vec<String> = notes.iter().map(|note| normalize(&note.text)).collect();
    if let Some(index) = texts.iter().position(|text| *text == query) {
        return Ok(index);
    }
    let mut matches = texts
        .iter()
        .enumerate()
        .filter(|(_, text)| text.contains(&query));
    match (matches.next(), matches.next()) {
        (Some((index, _)), None) => Ok(index),
        (Some(_), Some(_)) => Err(DomainError::invalid("several notes match: give the number")),
        _ => Err(DomainError::invalid("no note matches")),
    }
}

fn render(notes: &[Note], locale: Locale) -> String {
    if notes.is_empty() {
        return phrase("No notes yet.", "Заметок пока нет.")
            .get(locale)
            .into();
    }
    let heading = phrase("Notes", "Заметки").get(locale);
    let mut text = format!("{heading} ({}):", notes.len());
    for (i, note) in notes.iter().enumerate() {
        text.push_str(&format!("\n{}. {}", i + 1, note.text));
    }
    text
}

#[async_trait]
impl Tool for NoteTool {
    fn spec(&self) -> ToolSpec {
        let (name, description, parameters) = match self.kind {
            NoteKind::Add => (
                "note.add",
                "Save a short personal note for the user to read back later (\"запиши, \
                 что...\", \"make a note...\"). Not for shopping or to-do items: use \
                 list.add.",
                json!({
                    "type": "object",
                    "properties": { "text": { "type": "string", "description": "The note" } },
                    "required": ["text"],
                    "additionalProperties": false
                }),
            ),
            NoteKind::List => (
                "note.list",
                "Read the user's notes, numbered, oldest first.",
                json!({ "type": "object", "properties": {}, "additionalProperties": false }),
            ),
            NoteKind::Delete => (
                "note.delete",
                "Delete one of the user's notes by its number from note.list or by a piece of \
                 its text.",
                json!({
                    "type": "object",
                    "properties": {
                        "number": { "type": "integer", "minimum": 1 },
                        "text": { "type": "string" }
                    },
                    "additionalProperties": false
                }),
            ),
        };
        ToolSpec {
            name: name.into(),
            description: description.into(),
            parameters,
        }
    }

    fn capability(&self) -> &str {
        match self.kind {
            NoteKind::Add => "note.add",
            NoteKind::List => "note.list",
            NoteKind::Delete => "note.delete",
        }
    }

    fn risk(&self) -> Risk {
        match self.kind {
            NoteKind::List => Risk::Read,
            NoteKind::Add | NoteKind::Delete => Risk::Act,
        }
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        Ok(ToolOutput {
            content: self.run(ctx, &args).await?,
            tainted: false,
        })
    }
}
