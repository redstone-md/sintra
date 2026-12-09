//! Channels domain.
//!
//! A channel turns platform events into [`InboundEvent`]s and delivers
//! [`OutboundMessage`]s. The agent never sees platform types. Capabilities tell the
//! agent what a channel can do, for example whether it can stream edits or play
//! audio, so behaviour degrades gracefully.

pub mod domain;

pub use domain::caps::Caps;
pub use domain::channel::{Channel, InboundSink};
pub use domain::event::{InboundEvent, Modality, OutboundMessage, VoiceMeta};
