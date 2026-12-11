//! Finds skills in the workspace, the user's directory and the builtins.

use crate::domain::error::SkillError;
use crate::domain::frontmatter::parse;
use crate::domain::skill::{Skill, SkillMeta, SkillTier, valid_name};
use crate::infrastructure::builtin::BUILTIN;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Name of the skill file inside a skill directory.
pub const SKILL_FILE: &str = "SKILL.md";

/// The skill directories in lookup order. Directories are read on every
/// call, so a skill added or edited on disk is seen at the next turn.
pub struct SkillCatalog {
    workspace: Option<PathBuf>,
    user: Option<PathBuf>,
    builtins: bool,
}

impl SkillCatalog {
    /// A catalog over `workspace` (the `skills/` beside `sintra.toml`),
    /// `user` (where installs go) and the builtins.
    pub fn new(workspace: Option<PathBuf>, user: Option<PathBuf>) -> Self {
        Self {
            workspace,
            user,
            builtins: true,
        }
    }

    /// Leaves the builtins out; for tests.
    pub fn without_builtins(mut self) -> Self {
        self.builtins = false;
        self
    }

    /// The workspace directory, where skills are created and edited.
    pub fn workspace_dir(&self) -> Option<&Path> {
        self.workspace.as_deref()
    }

    /// The directory installs go to.
    pub fn user_dir(&self) -> Option<&Path> {
        self.user.as_deref()
    }

    /// Every skill by name, switched off or not; the first tier that has a
    /// name wins, so a switched-off workspace copy hides a builtin. Invalid
    /// skills are skipped with a warning.
    pub fn list(&self) -> Vec<SkillMeta> {
        let mut found: BTreeMap<String, SkillMeta> = BTreeMap::new();
        for skill in self.scan() {
            found.entry(skill.meta.name.clone()).or_insert(skill.meta);
        }
        found.into_values().collect()
    }

    /// The skill called `name`, with its instructions, for the model:
    /// a switched-off skill is refused.
    pub fn read(&self, name: &str) -> Result<Skill, SkillError> {
        let skill = self.find(name)?;
        if !skill.meta.enabled {
            return Err(SkillError::Disabled(name.to_owned()));
        }
        Ok(skill)
    }

    /// The skill called `name`, switched off or not, for the owner.
    pub fn find(&self, name: &str) -> Result<Skill, SkillError> {
        if !valid_name(name) {
            return Err(SkillError::InvalidName(name.to_owned()));
        }
        self.scan()
            .into_iter()
            .find(|skill| skill.meta.name == name)
            .ok_or_else(|| SkillError::NotFound(name.to_owned()))
    }

    fn scan(&self) -> Vec<Skill> {
        let mut skills = Vec::new();
        let dirs = [
            (SkillTier::Workspace, &self.workspace),
            (SkillTier::User, &self.user),
        ];
        for (tier, root) in dirs {
            if let Some(root) = root {
                skills.extend(read_root(root, tier));
            }
        }
        if self.builtins {
            for (dir, text) in BUILTIN {
                match parse(text, dir) {
                    Ok(doc) => skills.push(Skill {
                        meta: SkillMeta {
                            name: doc.name,
                            description: doc.description,
                            tier: SkillTier::Builtin,
                            dir: None,
                            enabled: doc.enabled,
                        },
                        body: doc.body,
                    }),
                    Err(error) => tracing::warn!(%dir, %error, "invalid builtin skill"),
                }
            }
        }
        skills
    }
}

/// The skills directly under `root`, sorted by directory name.
fn read_root(root: &Path, tier: SkillTier) -> Vec<Skill> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.join(SKILL_FILE).is_file())
        .collect();
    dirs.sort();
    dirs.into_iter()
        .filter_map(|dir| match read_skill(&dir, tier) {
            Ok(skill) => Some(skill),
            Err(error) => {
                tracing::warn!(dir = %dir.display(), %error, "skipped a skill");
                None
            }
        })
        .collect()
}

/// Reads the skill in `dir`.
pub(crate) fn read_skill(dir: &Path, tier: SkillTier) -> Result<Skill, SkillError> {
    let text = std::fs::read_to_string(dir.join(SKILL_FILE))?;
    let fallback = dir
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let doc = parse(&text, &fallback)?;
    Ok(Skill {
        meta: SkillMeta {
            name: doc.name,
            description: doc.description,
            tier,
            dir: Some(dir.to_path_buf()),
            enabled: doc.enabled,
        },
        body: doc.body,
    })
}

#[cfg(test)]
mod tests {
    use super::SkillCatalog;
    use crate::domain::skill::SkillTier;
    use std::path::Path;

    fn write(root: &Path, dir: &str, description: &str) {
        let path = root.join(dir);
        std::fs::create_dir_all(&path).unwrap();
        let text =
            format!("---\nname: {dir}\ndescription: {description}\n---\nBody of {description}");
        std::fs::write(path.join("SKILL.md"), text).unwrap();
    }

    #[test]
    fn the_workspace_wins_over_the_user_dir_and_the_builtins() {
        let workspace = tempfile::tempdir().unwrap();
        let user = tempfile::tempdir().unwrap();
        write(workspace.path(), "notes", "workspace notes");
        write(user.path(), "notes", "user notes");
        write(user.path(), "skill-creator", "user creator");
        write(user.path(), "bad_name", "skipped");
        let catalog = SkillCatalog::new(
            Some(workspace.path().to_path_buf()),
            Some(user.path().to_path_buf()),
        );
        let names: Vec<(String, SkillTier)> = catalog
            .list()
            .into_iter()
            .map(|s| (s.name, s.tier))
            .collect();
        assert_eq!(
            names,
            vec![
                ("notes".into(), SkillTier::Workspace),
                ("skill-creator".into(), SkillTier::User),
            ]
        );
        assert_eq!(
            catalog.read("notes").unwrap().body,
            "Body of workspace notes"
        );
        let builtin_only = SkillCatalog::new(None, None);
        assert_eq!(
            builtin_only.read("skill-creator").unwrap().meta.tier,
            SkillTier::Builtin
        );
        assert!(catalog.read("../notes").is_err());
    }
}
