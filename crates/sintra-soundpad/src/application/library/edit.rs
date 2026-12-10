//! Changing the soundpad: adding, editing and deleting sounds, and
//! picking up files put into the directory by hand.

use super::formats::{FORMATS, ext_of, mime};
use super::{SLACK, Soundpad, duration_ms, not_found};
use crate::domain::entry::{NewSound, SoundChange, SoundEntry, SourceKind};
use crate::domain::entry::{checked_name, checked_words};
use crate::infrastructure::index_file::{INDEX_FILE, io};
use sintra_shared::DomainError;
use std::path::PathBuf;
use std::sync::Arc;

impl Soundpad {
    /// Stores `bytes` as a new sound with extension `ext`. The file is
    /// decoded first, so only audio is kept.
    pub async fn add(
        &self,
        bytes: &[u8],
        ext: &str,
        sound: NewSound,
    ) -> Result<SoundEntry, DomainError> {
        let ext = ext.trim_start_matches('.').to_ascii_lowercase();
        if !FORMATS.iter().any(|(known, _)| *known == ext) {
            return Err(DomainError::invalid(format!(
                "{ext} files are not supported; use MP3, Ogg, Opus or WAV"
            )));
        }
        let name = checked_name(&sound.name).map_err(DomainError::invalid)?;
        let aliases = checked_words(&sound.aliases).map_err(DomainError::invalid)?;
        let tags = checked_words(&sound.tags).map_err(DomainError::invalid)?;
        let dir = &self.settings.dir;
        std::fs::create_dir_all(dir).map_err(|e| io(dir, &e))?;
        let id = self.read().free_id(&name);
        let file = format!("{id}.{ext}");
        let path = dir.join(&file);
        tokio::fs::write(&path, bytes)
            .await
            .map_err(|e| io(&path, &e))?;
        let limit = self.settings.max_length + SLACK;
        let raw = match self.decoder.decode(&path, limit).await {
            Ok(raw) if !raw.samples.is_empty() => raw,
            outcome => {
                let _ = tokio::fs::remove_file(&path).await;
                let reason = outcome.err().map(|e| e.message().to_owned());
                return Err(DomainError::invalid(format!(
                    "the file is not playable audio{}",
                    reason.map(|r| format!(": {r}")).unwrap_or_default()
                )));
            }
        };
        let pcm = raw.normalized(self.settings.max_length);
        let entry = SoundEntry {
            id: id.clone(),
            name,
            aliases,
            tags,
            file,
            source: sound.source,
            url: sound.url,
            licence: sound.licence,
            attribution: sound.attribution,
            duration_ms: duration_ms(&pcm),
            loudness_db: raw.loudness_db(),
            trimmed: raw.duration() > self.settings.max_length,
            added: Some(jiff::Timestamp::now().to_string()),
        };
        self.write(|index| {
            index.sounds.push(entry.clone());
            Ok(())
        })?;
        self.cache().insert(id, Arc::new(pcm));
        Ok(entry)
    }

    /// Renames a sound or replaces its aliases or tags.
    pub fn update(&self, id: &str, change: SoundChange) -> Result<SoundEntry, DomainError> {
        let name = change.name.as_deref().map(checked_name).transpose();
        let aliases = change.aliases.as_deref().map(checked_words).transpose();
        let tags = change.tags.as_deref().map(checked_words).transpose();
        let (name, aliases, tags) = (
            name.map_err(DomainError::invalid)?,
            aliases.map_err(DomainError::invalid)?,
            tags.map_err(DomainError::invalid)?,
        );
        self.write(|index| {
            let entry = index.get_mut(id).ok_or_else(|| not_found(id))?;
            if let Some(name) = name {
                entry.name = name;
            }
            if let Some(aliases) = aliases {
                entry.aliases = aliases;
            }
            if let Some(tags) = tags {
                entry.tags = tags;
            }
            Ok(entry.clone())
        })
    }

    /// Deletes a sound and its file.
    pub fn remove(&self, id: &str) -> Result<SoundEntry, DomainError> {
        let entry = self.write(|index| index.remove(id).ok_or_else(|| not_found(id)))?;
        self.cache().remove(id);
        let path = self.settings.dir.join(&entry.file);
        if let Err(error) = std::fs::remove_file(&path)
            && error.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(path = %path.display(), %error, "cannot delete a sound file");
        }
        Ok(entry)
    }

    /// The file of a sound and its MIME type, for a browser to play.
    pub fn file(&self, id: &str) -> Result<(PathBuf, &'static str), DomainError> {
        let entry = self.read().get(id).cloned().ok_or_else(|| not_found(id))?;
        Ok((self.settings.dir.join(&entry.file), mime(&entry.file)))
    }

    /// Picks up audio files added to the directory by hand and forgets
    /// sounds whose file is gone.
    pub fn rescan(&self) {
        let Ok(dir) = std::fs::read_dir(&self.settings.dir) else {
            return;
        };
        let files: Vec<String> = dir
            .filter_map(|e| e.ok()?.file_name().into_string().ok())
            .filter(|name| name != INDEX_FILE && ext_of(name).is_some())
            .collect();
        let outcome = self.write(|index| {
            let before = index.sounds.len();
            index.sounds.retain(|s| files.contains(&s.file));
            let mut changed = index.sounds.len() != before;
            for file in &files {
                if index.uses(file) {
                    continue;
                }
                let stem = file
                    .rsplit_once('.')
                    .map_or(file.as_str(), |(stem, _)| stem);
                let name = stem.replace(['_', '-'], " ");
                index
                    .sounds
                    .push(local_entry(index.free_id(&name), name, file.clone()));
                changed = true;
            }
            Ok(changed)
        });
        if let Err(error) = outcome {
            tracing::warn!(error = %error.message(), "cannot update the soundpad index");
        }
    }
}

fn local_entry(id: String, name: String, file: String) -> SoundEntry {
    SoundEntry {
        id,
        name,
        aliases: Vec::new(),
        tags: Vec::new(),
        file,
        source: SourceKind::Local,
        url: None,
        licence: None,
        attribution: None,
        duration_ms: 0,
        loudness_db: None,
        trimmed: false,
        added: None,
    }
}
