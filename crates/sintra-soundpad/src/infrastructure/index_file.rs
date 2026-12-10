//! The index file, `soundpad.toml`, written atomically so a crash never
//! leaves half an index.

use crate::domain::catalog::SoundIndex;
use sintra_shared::DomainError;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Name of the index inside the soundpad directory.
pub const INDEX_FILE: &str = "soundpad.toml";

/// Reads and writes the index of one directory.
#[derive(Debug, Clone)]
pub struct IndexFile {
    path: PathBuf,
}

impl IndexFile {
    /// The index of `dir`.
    pub fn new(dir: &Path) -> Self {
        Self {
            path: dir.join(INDEX_FILE),
        }
    }

    /// The saved index; an empty one when there is no file yet.
    pub fn load(&self) -> Result<SoundIndex, DomainError> {
        let text = match std::fs::read_to_string(&self.path) {
            Ok(text) => text,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(SoundIndex::default());
            }
            Err(error) => return Err(io(&self.path, &error)),
        };
        toml::from_str(&text).map_err(|error| {
            DomainError::invalid(format!("{} is not valid: {error}", self.path.display()))
        })
    }

    /// Renames an unreadable index to `soundpad.toml.broken`, so starting
    /// over with an empty one never destroys the names and aliases in it.
    pub fn set_aside(&self) -> Result<PathBuf, DomainError> {
        let aside = self.path.with_extension("toml.broken");
        std::fs::rename(&self.path, &aside).map_err(|e| io(&self.path, &e))?;
        Ok(aside)
    }

    /// Replaces the saved index.
    pub fn save(&self, index: &SoundIndex) -> Result<(), DomainError> {
        let dir = self.path.parent().unwrap_or(Path::new("."));
        let text = toml::to_string_pretty(index)
            .map_err(|e| DomainError::invalid(format!("cannot write the index: {e}")))?;
        let mut file = tempfile::NamedTempFile::new_in(dir).map_err(|e| io(dir, &e))?;
        file.write_all(text.as_bytes())
            .map_err(|e| io(&self.path, &e))?;
        file.persist(&self.path)
            .map_err(|e| io(&self.path, &e.error))?;
        Ok(())
    }
}

/// An I/O failure on `path` as a domain error.
pub fn io(path: &Path, error: &std::io::Error) -> DomainError {
    DomainError::unavailable(format!("{}: {error}", path.display()))
}
