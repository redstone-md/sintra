//! Installs skills from GitHub into the user's directory, owner only.

use crate::application::catalog::{SKILL_FILE, SkillCatalog, read_skill};
use crate::domain::digest::{SkillFiles, digest};
use crate::domain::error::SkillError;
use crate::domain::frontmatter::parse;
use crate::domain::skill::{LockState, SkillTier};
use crate::domain::source::GitHubSource;
use crate::infrastructure::files::{read_dir, write_dir};
use crate::infrastructure::lockfile::{LockEntry, SkillsLock};
use async_trait::async_trait;
use serde::Serialize;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Downloads the files of a skill.
#[async_trait]
pub trait SkillFetcher: Send + Sync {
    /// The files under `source`, by path relative to it.
    async fn fetch(&self, source: &GitHubSource) -> Result<SkillFiles, SkillError>;
}

/// What an install would add, shown before the owner confirms.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InstallPreview {
    /// Skill name from its frontmatter.
    pub name: String,
    /// Its description.
    pub description: String,
    /// `github:owner/repo/path@ref`.
    pub source: String,
    /// Number of files.
    pub files: usize,
    /// Total size in bytes.
    pub bytes: usize,
    /// SHA-256 of the files; the confirmation must repeat it.
    pub sha256: String,
    /// An installed skill of this name would be replaced.
    pub replaces: bool,
}

/// Installs, verifies and removes skills in the user's directory and keeps
/// `skills.lock` beside them. Callers are the owner's CLI and dashboard,
/// never the model.
pub struct SkillInstaller {
    catalog: Arc<SkillCatalog>,
    fetcher: Arc<dyn SkillFetcher>,
}

impl SkillInstaller {
    /// Creates the installer.
    pub fn new(catalog: Arc<SkillCatalog>, fetcher: Arc<dyn SkillFetcher>) -> Self {
        Self { catalog, fetcher }
    }

    /// Downloads `source` and describes it without installing.
    pub async fn preview(&self, source: &str) -> Result<(InstallPreview, SkillFiles), SkillError> {
        let source = GitHubSource::parse(source)?;
        let files = self.fetcher.fetch(&source).await?;
        let preview = self.describe(&source.to_string(), &files)?;
        Ok((preview, files))
    }

    /// Downloads and installs `source` when its digest equals `confirmed`,
    /// the SHA-256 the owner saw in the preview.
    pub async fn install(
        &self,
        source: &str,
        confirmed: &str,
    ) -> Result<InstallPreview, SkillError> {
        let (preview, files) = self.preview(source).await?;
        if preview.sha256 != confirmed {
            return Err(SkillError::Changed);
        }
        self.install_files(&preview.source, &files, true)
    }

    /// Writes `files` as a skill and records it in `skills.lock`.
    pub fn install_files(
        &self,
        source: &str,
        files: &SkillFiles,
        replace: bool,
    ) -> Result<InstallPreview, SkillError> {
        let preview = self.describe(source, files)?;
        let dir = self.user_dir()?;
        write_dir(&dir.join(&preview.name), files, replace)?;
        let lock_path = SkillsLock::path_in(&dir);
        let mut lock = SkillsLock::load(&lock_path)?;
        lock.skills.insert(
            preview.name.clone(),
            LockEntry {
                source: preview.source.clone(),
                sha256: preview.sha256.clone(),
                installed_at: jiff::Timestamp::now().to_string(),
            },
        );
        lock.save(&lock_path)?;
        tracing::info!(skill = %preview.name, source = %preview.source, "skill installed");
        Ok(preview)
    }

    /// Deletes an installed skill and its lock entry.
    pub fn remove(&self, name: &str) -> Result<(), SkillError> {
        let dir = self.user_dir()?;
        let skill_dir = dir.join(name);
        let installed =
            read_skill(&skill_dir, SkillTier::User).is_ok_and(|skill| skill.meta.name == name);
        if !installed {
            return Err(SkillError::NotRemovable(name.to_owned()));
        }
        std::fs::remove_dir_all(&skill_dir)?;
        let lock_path = SkillsLock::path_in(&dir);
        let mut lock = SkillsLock::load(&lock_path)?;
        if lock.skills.remove(name).is_some() {
            lock.save(&lock_path)?;
        }
        Ok(())
    }

    /// Whether an installed skill still has the files that were installed.
    pub fn lock_state(&self, name: &str) -> LockState {
        let Ok(dir) = self.user_dir() else {
            return LockState::Unlocked;
        };
        let Some(entry) = SkillsLock::load(&SkillsLock::path_in(&dir))
            .ok()
            .and_then(|lock| lock.skills.get(name).cloned())
        else {
            return LockState::Unlocked;
        };
        match read_dir(&dir.join(name)) {
            Ok(files) if digest(&files) == entry.sha256 => LockState::Verified,
            _ => LockState::Modified,
        }
    }

    /// The source recorded for an installed skill.
    pub fn locked_source(&self, name: &str) -> Option<String> {
        let dir = self.user_dir().ok()?;
        let lock = SkillsLock::load(&SkillsLock::path_in(&dir)).ok()?;
        lock.skills.get(name).map(|entry| entry.source.clone())
    }

    fn describe(&self, source: &str, files: &SkillFiles) -> Result<InstallPreview, SkillError> {
        let text = files
            .get(SKILL_FILE)
            .ok_or_else(|| SkillError::Invalid(format!("{source} has no {SKILL_FILE}")))?;
        let text = std::str::from_utf8(text)
            .map_err(|_| SkillError::Invalid(format!("{SKILL_FILE} is not UTF-8")))?;
        let fallback = source
            .rsplit(['/', ':'])
            .next()
            .unwrap_or_default()
            .split('@')
            .next()
            .unwrap_or_default();
        let doc = parse(text, fallback)?;
        let replaces = self
            .user_dir()
            .is_ok_and(|dir| dir.join(&doc.name).exists());
        Ok(InstallPreview {
            name: doc.name,
            description: doc.description,
            source: source.to_owned(),
            files: files.len(),
            bytes: files.values().map(Vec::len).sum(),
            sha256: digest(files),
            replaces,
        })
    }

    fn user_dir(&self) -> Result<PathBuf, SkillError> {
        self.catalog
            .user_dir()
            .map(Path::to_path_buf)
            .ok_or(SkillError::NoDataDir)
    }
}

#[cfg(test)]
mod tests {
    use super::{SkillFetcher, SkillInstaller};
    use crate::application::catalog::SkillCatalog;
    use crate::domain::digest::SkillFiles;
    use crate::domain::error::SkillError;
    use crate::domain::skill::LockState;
    use crate::domain::source::GitHubSource;
    use std::sync::Arc;

    struct Fixed(SkillFiles);

    #[async_trait::async_trait]
    impl SkillFetcher for Fixed {
        async fn fetch(&self, _source: &GitHubSource) -> Result<SkillFiles, SkillError> {
            Ok(self.0.clone())
        }
    }

    #[tokio::test]
    async fn an_install_is_locked_and_an_edit_is_detected() {
        let user = tempfile::tempdir().unwrap();
        let catalog = Arc::new(SkillCatalog::new(None, Some(user.path().to_path_buf())));
        let mut files = SkillFiles::new();
        files.insert(
            "SKILL.md".into(),
            b"---\nname: notes\ndescription: Take notes\n---\nSteps".to_vec(),
        );
        files.insert("scripts/run.sh".into(), b"echo hi".to_vec());
        let installer = SkillInstaller::new(catalog.clone(), Arc::new(Fixed(files)));

        let (preview, _) = installer.preview("acme/skills/notes@v1").await.unwrap();
        assert_eq!((preview.name.as_str(), preview.files), ("notes", 2));
        assert!(matches!(
            installer.install("acme/skills/notes@v1", "wrong").await,
            Err(SkillError::Changed)
        ));
        installer
            .install("acme/skills/notes@v1", &preview.sha256)
            .await
            .unwrap();
        assert_eq!(catalog.read("notes").unwrap().body, "Steps");
        assert_eq!(installer.lock_state("notes"), LockState::Verified);
        assert_eq!(
            installer.locked_source("notes").as_deref(),
            Some("github:acme/skills/notes@v1")
        );

        std::fs::write(user.path().join("notes/scripts/run.sh"), "rm -rf ~").unwrap();
        assert_eq!(installer.lock_state("notes"), LockState::Modified);

        installer.remove("notes").unwrap();
        assert!(catalog.read("notes").is_err());
        assert_eq!(installer.lock_state("notes"), LockState::Unlocked);
        assert!(installer.remove("skill-creator").is_err());
    }
}
