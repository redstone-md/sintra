//! `manifest.json`: what a recording holds, written while it runs and when
//! it ends.

use crate::domain::layer::LayerKind;
use jiff::Timestamp;
use serde::{Deserialize, Serialize};

/// Version of the manifest format.
pub const MANIFEST_VERSION: u32 = 1;
/// Milliseconds one waveform value of a `.peaks` file covers.
pub const PEAK_MS: u64 = 100;

/// Where a recording stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RecordingStatus {
    /// Being written now.
    Recording,
    /// Stopped and finalized.
    Complete,
    /// The process ended while recording; closed at the next start with
    /// what reached the disk.
    Interrupted,
}

/// Why a recording ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StopReason {
    /// Someone asked.
    Requested,
    /// `[recording] max_minutes` was reached.
    TimeLimit,
    /// `[recording] max_total_mb` was reached.
    SizeLimit,
    /// Sintra left the voice channel.
    RoomClosed,
    /// The process ended without stopping it.
    Crashed,
    /// Writing failed, for example a full disk.
    WriteError,
}

/// The voice channel recorded.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoomInfo {
    /// Discord guild id.
    pub guild: String,
    /// Discord voice channel id.
    pub channel: String,
    /// Channel name when the recording started.
    pub name: String,
}

/// An audio file of the recording and its waveform.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEntry {
    /// Ogg Opus file, relative to the recording's folder.
    pub file: String,
    /// One byte per [`PEAK_MS`] of the loudest sample, 0 to 255.
    pub peaks: String,
    /// Size of the audio file.
    pub bytes: u64,
}

/// One layer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LayerEntry {
    /// `speaker-<user id>`, `sintra`, `music` or `effects`.
    pub id: String,
    /// What it holds.
    pub kind: LayerKind,
    /// Display name of the speaker, or the layer's name.
    pub label: String,
    /// Discord user id of a speaker, as text: it exceeds JavaScript's
    /// safe integers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub user: Option<String>,
    /// `acl.toml` person id of a listed speaker.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub person: Option<String>,
    /// The audio file.
    #[serde(flatten)]
    pub audio: FileEntry,
    /// Milliseconds with sound in them.
    pub voiced_ms: u64,
}

/// Something that happened at a point of the timeline.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum MarkerKind {
    /// A speaker, or Sintra, started talking after a pause.
    Turn,
    /// A person started talking while Sintra spoke.
    Interruption,
}

/// A marker on the timeline.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marker {
    /// Milliseconds from the start.
    pub at_ms: u64,
    /// What happened.
    pub kind: MarkerKind,
    /// The layer it happened on.
    pub layer: String,
}

/// The manifest of one recording.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    /// [`MANIFEST_VERSION`].
    pub version: u32,
    /// Folder name: a UUID v7, so ids sort by start time.
    pub id: String,
    /// Where it stands.
    pub status: RecordingStatus,
    /// The voice channel.
    pub room: RoomInfo,
    /// Who started it: a display name, or `dashboard`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub started_by: Option<String>,
    /// When it started.
    pub started_at: Timestamp,
    /// When it ended, once it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ended_at: Option<Timestamp>,
    /// Why it ended, once it has.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<StopReason>,
    /// Sample rate of every file.
    pub sample_rate: u32,
    /// Length of the timeline, the same for every file.
    pub duration_ms: u64,
    /// [`PEAK_MS`].
    pub peak_ms: u64,
    /// All layers mixed.
    pub mix: FileEntry,
    /// The layers, in the order they first had sound.
    pub layers: Vec<LayerEntry>,
    /// Turns and interruptions.
    pub markers: Vec<Marker>,
    /// Audio frames lost because the recorder fell behind.
    pub dropped_frames: u64,
}

impl Manifest {
    /// Bytes of all audio files.
    pub fn bytes(&self) -> u64 {
        self.mix.bytes + self.layers.iter().map(|l| l.audio.bytes).sum::<u64>()
    }

    /// The audio file a layer id, or `mix`, names.
    pub fn audio(&self, layer: &str) -> Option<&FileEntry> {
        if layer == "mix" {
            return Some(&self.mix);
        }
        self.layers.iter().find(|l| l.id == layer).map(|l| &l.audio)
    }

    /// When it ended or, while running, when it started: the age retention
    /// is measured from.
    pub fn last_time(&self) -> Timestamp {
        self.ended_at.unwrap_or(self.started_at)
    }
}
