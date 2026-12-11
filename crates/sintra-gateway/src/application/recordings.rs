//! The dashboard's recordings: list, serve, delete, and start, stop and
//! play them in the voice rooms, as the owner who holds the gateway token.

use crate::domain::error::GatewayError;
use crate::domain::recordings::RecordingsDto;
use sintra_recording::{Manifest, RecordingLibrary, RecordingRooms};
use sintra_shared::DomainError;
use std::path::PathBuf;
use std::sync::Arc;

/// `/recordings` use cases.
pub struct RecordingService {
    library: Option<RecordingLibrary>,
    rooms: Option<Arc<dyn RecordingRooms>>,
}

impl RecordingService {
    /// The service; `library` is `None` when `[recording] enabled` is off,
    /// `rooms` without Discord voice.
    pub fn new(library: Option<RecordingLibrary>, rooms: Option<Arc<dyn RecordingRooms>>) -> Self {
        Self { library, rooms }
    }

    fn library(&self) -> Result<&RecordingLibrary, GatewayError> {
        self.library.as_ref().ok_or_else(|| {
            err(DomainError::unavailable(
                "recording is turned off in the settings",
            ))
        })
    }

    fn rooms(&self) -> Result<&Arc<dyn RecordingRooms>, GatewayError> {
        self.rooms
            .as_ref()
            .ok_or_else(|| err(DomainError::unavailable("Discord voice is off")))
    }

    /// Every recording and the rooms Sintra is in.
    pub async fn list(&self) -> Result<RecordingsDto, GatewayError> {
        let library = self.library()?;
        let limits = library.limits();
        let rooms = match &self.rooms {
            Some(rooms) => rooms.rooms().await,
            None => Vec::new(),
        };
        Ok(RecordingsDto {
            dir: library.dir().display().to_string(),
            max_minutes: limits.max_duration.as_secs() / 60,
            keep_days: limits.keep_for.map_or(0, |k| k.as_secs() / 86_400),
            max_total_mb: limits.max_total_bytes / (1024 * 1024),
            used_bytes: library.total_bytes(),
            rooms,
            recordings: library.list(),
        })
    }

    /// One recording.
    pub fn get(&self, id: &str) -> Result<Manifest, GatewayError> {
        self.library()?.get(id).map_err(err)
    }

    /// Deletes a finished recording.
    pub fn delete(&self, id: &str) -> Result<Manifest, GatewayError> {
        self.library()?.delete(id).map_err(err)
    }

    /// The file of a layer or the mix, and the name to download it as.
    pub fn audio(&self, id: &str, layer: &str) -> Result<(PathBuf, String), GatewayError> {
        let path = self.library()?.audio(id, layer).map_err(err)?;
        let short: String = id.chars().take(8).collect();
        Ok((path, format!("recording-{short}-{layer}.opus")))
    }

    /// The waveform of a layer or the mix.
    pub fn peaks(&self, id: &str, layer: &str) -> Result<Vec<u8>, GatewayError> {
        self.library()?.peaks(id, layer).map_err(err)
    }

    /// Starts recording a room; the recording's id.
    pub async fn start(&self, room: &str) -> Result<String, GatewayError> {
        self.library()?;
        self.rooms()?.start(room).await.map_err(err)
    }

    /// Stops a room's recording.
    pub async fn stop(&self, room: &str) -> Result<Manifest, GatewayError> {
        self.rooms()?.stop(room).await.map_err(err)
    }

    /// Plays a recording in a room; the title it plays under.
    pub async fn play(
        &self,
        id: &str,
        room: &str,
        layer: Option<&str>,
    ) -> Result<String, GatewayError> {
        self.get(id)?;
        self.rooms()?.play(room, id, layer).await.map_err(err)
    }
}

fn err(error: DomainError) -> GatewayError {
    GatewayError::Recording(error)
}
