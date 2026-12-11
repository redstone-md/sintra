//! What `/api/v1/recordings` sends and accepts.

use serde::{Deserialize, Serialize};
use sintra_recording::{Manifest, RoomView};

/// `GET /recordings`.
#[derive(Debug, Serialize)]
pub struct RecordingsDto {
    /// The recordings folder.
    pub dir: String,
    /// `[recording] max_minutes`.
    pub max_minutes: u64,
    /// `[recording] keep_days`; 0 keeps recordings.
    pub keep_days: u64,
    /// `[recording] max_total_mb`.
    pub max_total_mb: u64,
    /// Bytes the folder holds.
    pub used_bytes: u64,
    /// Voice rooms Sintra is in; empty without Discord voice.
    pub rooms: Vec<RoomView>,
    /// Every recording, newest first.
    pub recordings: Vec<Manifest>,
}

/// `POST /recordings/{id}/play`.
#[derive(Debug, Deserialize)]
pub struct PlayBody {
    /// The room key from [`RoomView::key`].
    pub room: String,
    /// A layer id; the mix when omitted.
    #[serde(default)]
    pub layer: Option<String>,
}

/// `?download=1` asks for an attachment.
#[derive(Debug, Default, Deserialize)]
pub struct AudioQuery {
    /// Send `Content-Disposition: attachment`.
    #[serde(default)]
    pub download: Option<u8>,
}

/// The answer to a start or a play.
#[derive(Debug, Serialize)]
pub struct StartedDto {
    /// The recording's id, or the title playing.
    pub id: String,
}
