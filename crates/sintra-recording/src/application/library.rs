//! The recordings folder: starting recordings, listing, serving and
//! deleting them, retention and closing recordings a crash left open.

use crate::application::library_files::{self, Folder};
use crate::application::recorder::{Recorder, RecorderEvents};
use crate::application::session::{Session, SessionStart};
use crate::domain::limits::RecordingLimits;
use crate::domain::manifest::{Manifest, RecordingStatus, RoomInfo};
use jiff::{SignedDuration, Timestamp};
use sintra_shared::{DomainError, ErrorKind};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// Where recordings go and how much is kept.
#[derive(Debug, Clone)]
pub struct LibrarySettings {
    /// The recordings folder.
    pub dir: PathBuf,
    /// Length, age and size limits.
    pub limits: RecordingLimits,
}

/// The recordings folder. Cheap to clone.
#[derive(Clone)]
pub struct RecordingLibrary {
    inner: Arc<Inner>,
}

struct Inner {
    settings: LibrarySettings,
    /// Recordings being written in this process.
    active: Mutex<HashSet<String>>,
}

impl RecordingLibrary {
    /// The library over `settings.dir`; nothing is read yet.
    pub fn new(settings: LibrarySettings) -> Self {
        Self {
            inner: Arc::new(Inner {
                settings,
                active: Mutex::default(),
            }),
        }
    }

    /// The recordings folder.
    pub fn dir(&self) -> &Path {
        &self.inner.settings.dir
    }

    /// The configured limits.
    pub fn limits(&self) -> RecordingLimits {
        self.inner.settings.limits
    }

    /// Starts a recording of `room`. `events` hears when it stops by itself.
    pub fn start(
        &self,
        room: RoomInfo,
        started_by: Option<String>,
        events: Arc<dyn RecorderEvents>,
    ) -> Result<Recorder, DomainError> {
        self.prune();
        if self.total_bytes() >= self.limits().max_total_bytes {
            return Err(DomainError::unavailable(
                "the recordings folder is full (max_total_mb)",
            ));
        }
        let start = SessionStart {
            id: uuid::Uuid::now_v7().to_string(),
            room,
            started_by,
            started_at: Timestamp::now(),
        };
        let session = Session::create(self.dir(), start)
            .map_err(|e| DomainError::unavailable(format!("cannot create the recording: {e}")))?;
        let id = session.id().to_owned();
        self.lock().insert(id.clone());
        Recorder::spawn(session, self.clone(), events).inspect_err(|_| self.release(&id))
    }

    /// Every recording, newest first.
    pub fn list(&self) -> Vec<Manifest> {
        let mut all: Vec<Manifest> = self.folders().into_iter().map(|f| f.manifest).collect();
        all.sort_by_key(|m| std::cmp::Reverse(m.started_at));
        all
    }

    /// One recording.
    pub fn get(&self, id: &str) -> Result<Manifest, DomainError> {
        Ok(self.folder(id)?.manifest)
    }

    /// Deletes a finished recording.
    pub fn delete(&self, id: &str) -> Result<Manifest, DomainError> {
        let folder = self.folder(id)?;
        if self.is_active(id) {
            return Err(DomainError::invalid(
                "stop the recording before deleting it",
            ));
        }
        std::fs::remove_dir_all(&folder.dir)
            .map_err(|e| DomainError::unavailable(format!("cannot delete the recording: {e}")))?;
        tracing::info!(recording = %id, "recording deleted");
        Ok(folder.manifest)
    }

    /// The Ogg Opus file of `layer` (a layer id or `mix`).
    pub fn audio(&self, id: &str, layer: &str) -> Result<PathBuf, DomainError> {
        let folder = self.folder(id)?;
        let entry = folder.manifest.audio(layer).ok_or_else(no_layer)?;
        Ok(folder.dir.join(&entry.file))
    }

    /// The waveform of `layer` (a layer id or `mix`): one byte per
    /// `peak_ms`.
    pub fn peaks(&self, id: &str, layer: &str) -> Result<Vec<u8>, DomainError> {
        let folder = self.folder(id)?;
        let entry = folder.manifest.audio(layer).ok_or_else(no_layer)?;
        Ok(std::fs::read(folder.dir.join(&entry.peaks)).unwrap_or_default())
    }

    /// Whether `id` is being written now.
    pub fn is_active(&self, id: &str) -> bool {
        self.lock().contains(id)
    }

    /// Closes recordings the last run left open, with what reached the
    /// disk; run once at start. Returns how many were closed.
    pub fn recover(&self) -> usize {
        let open: Vec<Folder> = self
            .folders()
            .into_iter()
            .filter(|f| f.manifest.status == RecordingStatus::Recording)
            .filter(|f| !self.is_active(&f.manifest.id))
            .collect();
        for folder in &open {
            library_files::close(folder);
        }
        open.len()
    }

    /// Deletes finished recordings past `keep_days`, then the oldest ones
    /// while the folder is over `max_total_mb`. Returns how many went.
    pub fn prune(&self) -> usize {
        let limits = self.limits();
        let now = Timestamp::now();
        let mut finished: Vec<Folder> = self
            .folders()
            .into_iter()
            .filter(|f| f.manifest.status != RecordingStatus::Recording)
            .collect();
        finished.sort_by_key(|f| f.manifest.last_time());
        let mut total = self.total_bytes();
        let mut removed = 0;
        for folder in finished {
            let expired = limits.keep_for.is_some_and(|keep| {
                let keep = SignedDuration::try_from(keep).unwrap_or(SignedDuration::MAX);
                now.duration_since(folder.manifest.last_time()) > keep
            });
            if !expired && total <= limits.max_total_bytes {
                continue;
            }
            let size = library_files::folder_bytes(&folder.dir);
            if std::fs::remove_dir_all(&folder.dir).is_ok() {
                tracing::info!(recording = %folder.manifest.id, expired, "recording removed by retention");
                total = total.saturating_sub(size);
                removed += 1;
            }
        }
        removed
    }

    /// Bytes of the whole folder.
    pub fn total_bytes(&self) -> u64 {
        library_files::folder_bytes(self.dir())
    }

    /// Whether the folder is over `max_total_mb` even after older
    /// recordings were pruned; then `id`, running, must stop.
    pub(crate) fn over_size(&self, id: &str) -> bool {
        let limit = self.limits().max_total_bytes;
        if self.total_bytes() <= limit {
            return false;
        }
        self.prune();
        let over = self.total_bytes() > limit;
        if over {
            tracing::info!(recording = %id, "the recordings folder is full");
        }
        over
    }

    /// Closes `id` with what reached the disk, after finalizing failed.
    pub(crate) fn close_dangling(&self, id: &str) {
        if let Ok(folder) = self.folder(id) {
            library_files::close(&folder);
        }
    }

    /// Marks `id` as no longer written.
    pub(crate) fn release(&self, id: &str) {
        self.lock().remove(id);
    }

    fn folder(&self, id: &str) -> Result<Folder, DomainError> {
        // Only a UUID names a folder, so an id never reaches outside it.
        let uuid = uuid::Uuid::parse_str(id).map_err(|_| not_found())?;
        library_files::read(&self.dir().join(uuid.hyphenated().to_string())).ok_or_else(not_found)
    }

    fn folders(&self) -> Vec<Folder> {
        library_files::read_all(self.dir())
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.inner.active.lock().unwrap_or_else(|p| p.into_inner())
    }
}

fn not_found() -> DomainError {
    DomainError::new(ErrorKind::NotFound, "no such recording")
}

fn no_layer() -> DomainError {
    DomainError::new(ErrorKind::NotFound, "no such layer")
}
