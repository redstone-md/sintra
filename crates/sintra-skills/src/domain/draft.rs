//! A skill as the owner writes it on the dashboard, and its `SKILL.md`.

use crate::domain::error::SkillError;
use crate::domain::frontmatter::parse;
use crate::domain::skill::{MAX_DESCRIPTION, valid_name};
use serde::Deserialize;
use yaml_serde::{Mapping, Value};

/// Longest instructions, in characters; the prompt holds a few skills at once.
pub const MAX_BODY: usize = 40_000;

/// Names the API uses for its own paths under `/skills`.
const RESERVED: [&str; 2] = ["install", "active"];

/// The fields the editor sends.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkillDraft {
    /// Name, also the directory name.
    pub name: String,
    /// When to use the skill; the model reads it in the catalog.
    pub description: String,
    /// Markdown instructions.
    pub body: String,
    /// Whether the model may use it.
    #[serde(default = "enabled_by_default")]
    pub enabled: bool,
}

fn enabled_by_default() -> bool {
    true
}

impl SkillDraft {
    /// Trims the fields and checks them with the rules `SKILL.md` parsing
    /// applies, so a saved skill always loads.
    pub fn validated(mut self) -> Result<Self, SkillError> {
        self.name = self.name.trim().to_owned();
        self.description = self.description.trim().to_owned();
        self.body = self.body.trim().to_owned();
        if !valid_name(&self.name) || RESERVED.contains(&self.name.as_str()) {
            return Err(SkillError::InvalidName(self.name));
        }
        if self.description.is_empty() {
            return Err(SkillError::Invalid("description is missing".into()));
        }
        if self.description.chars().count() > MAX_DESCRIPTION {
            return Err(SkillError::Invalid(format!(
                "description is longer than {MAX_DESCRIPTION} characters"
            )));
        }
        if self.body.is_empty() {
            return Err(SkillError::Invalid("instructions are empty".into()));
        }
        if self.body.chars().count() > MAX_BODY {
            return Err(SkillError::Invalid(format!(
                "instructions are longer than {MAX_BODY} characters"
            )));
        }
        Ok(self)
    }

    /// `SKILL.md` text. `kept` holds the frontmatter keys of the file being
    /// replaced; the ones Sintra does not manage are written back after
    /// `name`, `description` and `enabled`.
    pub fn render(&self, kept: &Mapping) -> Result<String, SkillError> {
        let mut front = Mapping::new();
        front.insert("name".into(), self.name.clone().into());
        front.insert("description".into(), self.description.clone().into());
        if !self.enabled {
            front.insert("enabled".into(), Value::Bool(false));
        }
        for (key, value) in kept {
            let managed = matches!(key.as_str(), Some("name" | "description" | "enabled"));
            if !managed {
                front.insert(key.clone(), value.clone());
            }
        }
        let yaml = yaml_serde::to_string(&front)
            .map_err(|e| SkillError::Invalid(format!("frontmatter: {e}")))?;
        let text = format!("---\n{yaml}---\n\n{}\n", self.body);
        // The text must read back as this draft, or the catalog would skip it.
        let doc = parse(&text, &self.name)?;
        if doc.name != self.name || doc.description != self.description {
            return Err(SkillError::Invalid(
                "the frontmatter does not round-trip".into(),
            ));
        }
        Ok(text)
    }
}
