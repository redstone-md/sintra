//! Creates, edits, copies and deletes workspace skills for the owner.
//!
//! The catalog reads the skill directories on every call, so a saved skill
//! reaches the prompt catalog, `skills.read` and the active-skill block at
//! the next turn without a reload.

use crate::application::catalog::{SKILL_FILE, SkillCatalog};
use crate::domain::digest::SkillFiles;
use crate::domain::draft::SkillDraft;
use crate::domain::error::SkillError;
use crate::domain::frontmatter::front_fields;
use crate::domain::skill::{Skill, SkillTier};
use crate::infrastructure::files::{read_dir, write_dir};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use yaml_serde::Mapping;

/// Edits skills in the workspace directory (`skills/` beside
/// `sintra.toml`). Builtin and installed skills are read-only; a copy in the
/// workspace overrides them because the workspace is looked up first.
pub struct SkillEditor {
    catalog: Arc<SkillCatalog>,
}

impl SkillEditor {
    /// Creates the editor.
    pub fn new(catalog: Arc<SkillCatalog>) -> Self {
        Self { catalog }
    }

    /// Creates a skill; the name must be free in every tier, so a new skill
    /// never hides another by accident.
    pub fn create(&self, draft: SkillDraft) -> Result<Skill, SkillError> {
        let draft = draft.validated()?;
        if self.catalog.find(&draft.name).is_ok() {
            return Err(SkillError::Exists(draft.name));
        }
        let dir = self.workspace()?.join(&draft.name);
        if dir.exists() {
            return Err(SkillError::Exists(draft.name));
        }
        let mut files = SkillFiles::new();
        files.insert(
            SKILL_FILE.into(),
            draft.render(&Mapping::new())?.into_bytes(),
        );
        write_dir(&dir, &files, false)?;
        tracing::info!(skill = %draft.name, "skill created");
        self.catalog.find(&draft.name)
    }

    /// Saves a workspace skill; a new name renames its directory.
    pub fn update(&self, name: &str, draft: SkillDraft) -> Result<Skill, SkillError> {
        let draft = draft.validated()?;
        let dir = self.editable(name)?;
        let target = if draft.name == name {
            dir.clone()
        } else {
            self.free_target(&draft.name)?
        };
        let kept = front_fields(&std::fs::read_to_string(dir.join(SKILL_FILE))?);
        let text = draft.render(&kept)?;
        sintra_shared::write_atomic(&dir.join(SKILL_FILE), &text, None)?;
        if target != dir {
            std::fs::rename(&dir, &target)?;
        }
        tracing::info!(skill = %draft.name, "skill saved");
        self.catalog.find(&draft.name)
    }

    /// Copies any skill into the workspace as `new_name`, or under its own
    /// name to override a builtin or installed one. Its other files come
    /// along.
    pub fn copy(&self, name: &str, new_name: Option<&str>) -> Result<Skill, SkillError> {
        let source = self.catalog.find(name)?;
        let new_name = new_name.map_or(name, str::trim);
        if new_name == name && source.meta.tier == SkillTier::Workspace {
            return Err(SkillError::Exists(name.to_owned()));
        }
        let target = if new_name == name {
            self.workspace()?.join(name)
        } else {
            self.free_target(new_name)?
        };
        let (mut files, kept) = match &source.meta.dir {
            Some(dir) => {
                let files = read_dir(dir)?;
                let text = std::fs::read_to_string(dir.join(SKILL_FILE))?;
                (files, front_fields(&text))
            }
            None => (SkillFiles::new(), Mapping::new()),
        };
        let draft = SkillDraft {
            name: new_name.to_owned(),
            description: source.meta.description,
            body: source.body,
            enabled: source.meta.enabled,
        }
        .validated()?;
        files.insert(SKILL_FILE.into(), draft.render(&kept)?.into_bytes());
        write_dir(&target, &files, false)?;
        tracing::info!(from = %name, skill = %new_name, "skill copied to the workspace");
        self.catalog.find(new_name)
    }

    /// Deletes a workspace skill.
    pub fn delete(&self, name: &str) -> Result<(), SkillError> {
        let dir = self.editable(name)?;
        std::fs::remove_dir_all(dir)?;
        tracing::info!(skill = %name, "skill deleted");
        Ok(())
    }

    /// Whether `name` is a workspace skill, which this editor changes.
    pub fn is_editable(&self, name: &str) -> bool {
        self.editable(name).is_ok()
    }

    fn editable(&self, name: &str) -> Result<PathBuf, SkillError> {
        let skill = self.catalog.find(name)?;
        match (skill.meta.tier, skill.meta.dir) {
            (SkillTier::Workspace, Some(dir)) => Ok(dir),
            _ => Err(SkillError::NotEditable(name.to_owned())),
        }
    }

    /// The workspace directory for `name` when no skill uses the name.
    fn free_target(&self, name: &str) -> Result<PathBuf, SkillError> {
        let target = self.workspace()?.join(name);
        if self.catalog.find(name).is_ok() || target.exists() {
            return Err(SkillError::Exists(name.to_owned()));
        }
        Ok(target)
    }

    fn workspace(&self) -> Result<&Path, SkillError> {
        self.catalog.workspace_dir().ok_or(SkillError::NoWorkspace)
    }
}
