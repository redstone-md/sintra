//! The Discord voice hub as the ports the serve command wires, when
//! Discord is compiled in.

use crate::cli::channels;
use crate::runtime::Runtime;
use sintra_shared::StateStore;
use std::sync::Arc;

/// The Discord voice hub, when Discord is compiled in and its voice is on.
#[cfg(feature = "discord")]
pub(super) fn voice_hub(
    runtime: &Runtime,
    state: Arc<dyn StateStore>,
) -> anyhow::Result<Option<channels::VoiceHub>> {
    crate::cli::voice::hub(
        &runtime.store.get(),
        runtime.store.path(),
        &runtime.acl,
        state,
        runtime.sounds.bank.clone(),
        runtime.recordings.clone(),
    )
}

#[cfg(not(feature = "discord"))]
pub(super) fn voice_hub(
    _runtime: &Runtime,
    _state: Arc<dyn StateStore>,
) -> anyhow::Result<Option<channels::VoiceHub>> {
    Ok(None)
}

/// The hub as the port the music and voice tools use.
#[cfg(feature = "discord")]
pub(super) fn voice_control(
    voice: &Option<channels::VoiceHub>,
) -> Option<Arc<dyn sintra_voice::VoiceControl>> {
    voice.clone().map(|hub| Arc::new(hub) as _)
}

#[cfg(not(feature = "discord"))]
pub(super) fn voice_control(
    _voice: &Option<channels::VoiceHub>,
) -> Option<Arc<dyn sintra_voice::VoiceControl>> {
    None
}

/// The hub as the port the dashboard's recordings use.
#[cfg(feature = "discord")]
pub(super) fn recording_rooms(
    voice: &Option<channels::VoiceHub>,
) -> Option<Arc<dyn sintra_recording::RecordingRooms>> {
    voice.clone().map(|hub| Arc::new(hub) as _)
}

#[cfg(not(feature = "discord"))]
pub(super) fn recording_rooms(
    _voice: &Option<channels::VoiceHub>,
) -> Option<Arc<dyn sintra_recording::RecordingRooms>> {
    None
}
