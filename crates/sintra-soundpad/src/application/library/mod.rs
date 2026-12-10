//! The soundpad library: the sounds of one directory, found by name and
//! decoded on first play.

mod edit;
mod formats;

pub use formats::{FORMATS, ext_of, mime};

use crate::application::ports::Decoder;
use crate::domain::audio::Pcm;
use crate::domain::catalog::SoundIndex;
use crate::domain::entry::SoundEntry;
use crate::domain::matching::{rank, resolve};
use crate::infrastructure::index_file::IndexFile;
use sintra_shared::{DomainError, ErrorKind};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::Duration;

/// Decoded past the cap, to tell whether a file was cut.
pub(super) const SLACK: Duration = Duration::from_millis(200);

/// Where the soundpad lives and how long a sound may play.
#[derive(Debug, Clone)]
pub struct SoundpadSettings {
    /// The directory of the files and of `soundpad.toml`.
    pub dir: PathBuf,
    /// Longest a sound plays; longer files are cut with a fade.
    pub max_length: Duration,
}

/// The sounds of one directory.
pub struct Soundpad {
    settings: SoundpadSettings,
    file: IndexFile,
    index: RwLock<SoundIndex>,
    decoded: Mutex<HashMap<String, Arc<Pcm>>>,
    decoder: Arc<dyn Decoder>,
}

impl Soundpad {
    /// Opens the soundpad in `settings.dir`; the directory is created when
    /// the first sound is added. Audio files without an index entry are
    /// listed under their file name.
    pub fn open(settings: SoundpadSettings, decoder: Arc<dyn Decoder>) -> Self {
        let file = IndexFile::new(&settings.dir);
        let index = file.load().unwrap_or_else(|error| {
            match file.set_aside() {
                Ok(aside) => tracing::warn!(
                    error = %error.message(),
                    kept = %aside.display(),
                    "soundpad index unreadable; starting empty"
                ),
                Err(moved) => tracing::warn!(
                    error = %error.message(),
                    rename = %moved.message(),
                    "soundpad index unreadable; starting empty"
                ),
            }
            SoundIndex::default()
        });
        let pad = Self {
            settings,
            file,
            index: RwLock::new(index),
            decoded: Mutex::default(),
            decoder,
        };
        pad.rescan();
        pad
    }

    /// The directory.
    pub fn dir(&self) -> &Path {
        &self.settings.dir
    }

    /// Longest a sound plays.
    pub fn max_length(&self) -> Duration {
        self.settings.max_length
    }

    /// Every sound, in the order added.
    pub fn list(&self) -> Vec<SoundEntry> {
        self.read().sounds.clone()
    }

    /// The names the agent is taught, one per sound.
    pub fn names(&self) -> Vec<String> {
        self.read().sounds.iter().map(|s| s.name.clone()).collect()
    }

    /// The sound `query` names, if any matches well enough to play.
    pub fn resolve(&self, query: &str) -> Option<SoundEntry> {
        resolve(query, &self.read().sounds).cloned()
    }

    /// Up to `limit` sounds matching `query` by name or tag, best first.
    pub fn search(&self, query: &str, limit: usize) -> Vec<SoundEntry> {
        let index = self.read();
        rank(query, &index.sounds, true)
            .into_iter()
            .take(limit)
            .map(|m| m.entry.clone())
            .collect()
    }

    /// The sound `query` names, decoded, loudness-matched and capped.
    /// `None` when no sound matches or its file cannot be decoded.
    pub async fn play(&self, query: &str) -> Option<(SoundEntry, Arc<Pcm>)> {
        let entry = self.resolve(query)?;
        if let Some(pcm) = self.cache().get(&entry.id).cloned() {
            return Some((entry, pcm));
        }
        let path = self.settings.dir.join(&entry.file);
        let limit = self.settings.max_length + SLACK;
        let raw = match self.decoder.decode(&path, limit).await {
            Ok(raw) => raw,
            Err(error) => {
                tracing::warn!(sound = %entry.id, error = %error.message(), "cannot decode a sound");
                return None;
            }
        };
        let pcm = Arc::new(raw.normalized(self.settings.max_length));
        self.measured(&entry.id, &raw, &pcm);
        self.cache().insert(entry.id.clone(), pcm.clone());
        Some((entry, pcm))
    }

    /// Records what decoding found out about a sound, once.
    pub(super) fn measured(&self, id: &str, raw: &Pcm, pcm: &Pcm) {
        let cap = self.settings.max_length;
        let outcome = self.write(|index| {
            let Some(entry) = index.get_mut(id) else {
                return Ok(false);
            };
            if entry.loudness_db.is_some() {
                return Ok(false);
            }
            entry.loudness_db = raw.loudness_db();
            entry.duration_ms = duration_ms(pcm);
            entry.trimmed = raw.duration() > cap;
            Ok(true)
        });
        if let Err(error) = outcome {
            tracing::debug!(error = %error.message(), "cannot save a sound's loudness");
        }
    }

    pub(super) fn read(&self) -> std::sync::RwLockReadGuard<'_, SoundIndex> {
        self.index.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub(super) fn cache(&self) -> std::sync::MutexGuard<'_, HashMap<String, Arc<Pcm>>> {
        self.decoded.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `edit` on the index and saves it when the edit succeeds. A
    /// `bool` result saves only when true.
    pub(super) fn write<T: Saved>(
        &self,
        edit: impl FnOnce(&mut SoundIndex) -> Result<T, DomainError>,
    ) -> Result<T, DomainError> {
        let mut index = self.index.write().unwrap_or_else(PoisonError::into_inner);
        let mut draft = index.clone();
        let value = edit(&mut draft)?;
        if value.changed() {
            self.file.save(&draft)?;
        }
        *index = draft;
        Ok(value)
    }
}

/// Whether an edit's result means the index changed.
pub(super) trait Saved {
    fn changed(&self) -> bool;
}

impl Saved for bool {
    fn changed(&self) -> bool {
        *self
    }
}

impl Saved for SoundEntry {
    fn changed(&self) -> bool {
        true
    }
}

impl Saved for () {
    fn changed(&self) -> bool {
        true
    }
}

pub(super) fn duration_ms(pcm: &Pcm) -> u32 {
    u32::try_from(pcm.duration().as_millis()).unwrap_or(u32::MAX)
}

pub(super) fn not_found(id: &str) -> DomainError {
    DomainError::new(ErrorKind::NotFound, format!("no sound {id}"))
}

#[cfg(test)]
mod tests;
