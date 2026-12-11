//! Recordings of Discord voice rooms.
//!
//! A [`Recorder`] takes the audio a room hears as it happens: the decoded
//! voice of each speaker, Sintra's speech, music and sound effects. Each
//! source is a [`LayerKey`]; every layer is written to its own Ogg Opus file
//! on one timeline that starts with the recording, padded with silence, so
//! the files line up sample for sample. A mix of all layers is written
//! beside them, with a waveform summary per file and a JSON [`Manifest`].
//!
//! Audio is encoded and written as it arrives, a second or two behind real
//! time, so memory stays bounded and a crash loses at most the last pages.
//! The [`RecordingLibrary`] lists, serves and deletes recordings, applies
//! the retention limits and, at start, closes recordings a crash left open.
//! [`RecordingRooms`] is the port the voice adapter implements so the
//! dashboard can start and stop a room's recording.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::library::{LibrarySettings, RecordingLibrary};
pub use application::recorder::{Recorder, RecorderEvents};
pub use application::rooms::{RecordingRooms, RoomView};
pub use application::session::{Session, SessionStart};
pub use domain::layer::{LayerKey, LayerKind, Participant};
pub use domain::limits::RecordingLimits;
pub use domain::manifest::{
    FileEntry, LayerEntry, Manifest, Marker, MarkerKind, RecordingStatus, RoomInfo, StopReason,
};
pub use domain::pcm::{FRAME, SAMPLE_RATE};
