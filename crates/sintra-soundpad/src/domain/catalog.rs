//! The soundpad index: every sound with its names, kept as `soundpad.toml`.

use super::entry::SoundEntry;
use super::name::slug;
use serde::{Deserialize, Serialize};

/// The sounds of one soundpad, in the order they were added.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SoundIndex {
    /// The sounds.
    #[serde(default, rename = "sound")]
    pub sounds: Vec<SoundEntry>,
}

impl SoundIndex {
    /// The sound with `id`.
    pub fn get(&self, id: &str) -> Option<&SoundEntry> {
        self.sounds.iter().find(|s| s.id == id)
    }

    /// The sound with `id`, to edit.
    pub fn get_mut(&mut self, id: &str) -> Option<&mut SoundEntry> {
        self.sounds.iter_mut().find(|s| s.id == id)
    }

    /// Removes the sound with `id`.
    pub fn remove(&mut self, id: &str) -> Option<SoundEntry> {
        let at = self.sounds.iter().position(|s| s.id == id)?;
        Some(self.sounds.remove(at))
    }

    /// Whether a sound uses `file`.
    pub fn uses(&self, file: &str) -> bool {
        self.sounds.iter().any(|s| s.file == file)
    }

    /// An id from `name` that no sound has yet: `bruh`, then `bruh-2`.
    pub fn free_id(&self, name: &str) -> String {
        let base = slug(name);
        let taken = |id: &str| self.get(id).is_some();
        if !taken(&base) {
            return base;
        }
        (2..)
            .map(|n| format!("{base}-{n}"))
            .find(|id| !taken(id))
            .unwrap_or(base)
    }
}
