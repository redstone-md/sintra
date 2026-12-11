//! Discord voice: joining channels, per-speaker audio to the speech engine,
//! spoken replies, and music through songbird (DAVE end-to-end encryption
//! is handled by songbird with `davey`).

mod announce;
mod control;
mod hub;
mod live;
mod recording;
mod restore;
mod room;
mod settings;

pub use hub::VoiceHub;
pub(crate) use hub::parse_voice_handle;
pub(crate) use live::{Live, songbird, stream_client};
pub use settings::{RecordingSettings, VoiceSettings};
