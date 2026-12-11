//! The port the voice adapter implements so the dashboard can see the
//! rooms Sintra is in and start, stop and play recordings there.

use crate::domain::manifest::Manifest;
use async_trait::async_trait;
use serde::Serialize;
use sintra_shared::DomainError;

/// A voice room Sintra is in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RoomView {
    /// `<guild id>:<channel id>`.
    pub key: String,
    /// Guild name.
    pub guild: String,
    /// Voice channel name.
    pub channel: String,
    /// People in the channel.
    pub people: usize,
    /// The recording running there, if any.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recording: Option<String>,
}

/// Recording in the voice rooms, as the dashboard asks for it. Starting
/// announces the recording in the room exactly as a voice command does.
#[async_trait]
pub trait RecordingRooms: Send + Sync {
    /// Rooms Sintra is in now.
    async fn rooms(&self) -> Vec<RoomView>;

    /// Starts recording `room`; the recording's id.
    async fn start(&self, room: &str) -> Result<String, DomainError>;

    /// Stops recording `room`; the final manifest.
    async fn stop(&self, room: &str) -> Result<Manifest, DomainError>;

    /// Plays recording `id`, its `layer` or the mix, in `room`; the title
    /// it plays under.
    async fn play(&self, room: &str, id: &str, layer: Option<&str>) -> Result<String, DomainError>;
}
