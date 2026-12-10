//! `skills.lock`: where each installed skill came from and its SHA-256.

use crate::domain::error::SkillError;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

/// One installed skill.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
pub struct LockEntry {
    /// `github:owner/repo/path@ref`.
    pub source: String,
    /// Hex SHA-256 of the files, see [`digest`](crate::domain::digest::digest).
    pub sha256: String,
    /// When it was installed, RFC 3339.
    pub installed_at: String,
}

/// The lock file of a skills directory.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct SkillsLock {
    /// Entries by skill name.
    #[serde(default)]
    pub skills: BTreeMap<String, LockEntry>,
}

impl SkillsLock {
    /// File name inside the user skills directory.
    pub const FILE_NAME: &str = "skills.lock";

    /// The lock file of `dir`.
    pub fn path_in(dir: &Path) -> PathBuf {
        dir.join(Self::FILE_NAME)
    }

    /// Reads the file; a missing file is an empty lock.
    pub fn load(path: &Path) -> Result<Self, SkillError> {
        match std::fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text)
                .map_err(|e| SkillError::Io(format!("{}: {e}", path.display()))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    /// Replaces the file in one step.
    pub fn save(&self, path: &Path) -> Result<(), SkillError> {
        let text = toml::to_string_pretty(self).map_err(|e| SkillError::Io(e.to_string()))?;
        let dir = path.parent().unwrap_or(Path::new("."));
        std::fs::create_dir_all(dir)?;
        let mut file = tempfile::NamedTempFile::new_in(dir)?;
        file.write_all(text.as_bytes())?;
        file.persist(path)
            .map_err(|e| SkillError::Io(e.error.to_string()))?;
        Ok(())
    }
}
