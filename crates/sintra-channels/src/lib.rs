//! Channels domain.
//!
//! A channel turns platform events into [`InboundEvent`]s and delivers
//! [`OutboundMessage`]s. The agent never sees platform types. Capabilities tell the
//! agent what a channel can do, for example whether it can stream edits or play
//! audio, so behaviour degrades gracefully.

pub mod domain;
#[cfg(any(feature = "telegram", feature = "discord"))]
mod infrastructure;

#[cfg(feature = "discord")]
pub use infrastructure::discord;
#[cfg(feature = "telegram")]
pub use infrastructure::telegram;

pub use domain::addressing::GroupAddressing;
pub use domain::caps::Caps;
pub use domain::channel::{Channel, InboundSink};
pub use domain::delivery::{
    Announce, announce_handle, direct_conversation, direct_user, parse_announce,
};
pub use domain::event::{
    ConversationKind, InboundEvent, Modality, OutboundMessage, RoomMember, VoiceLine, VoiceMeta,
};
pub use domain::factory::{ChannelFactory, ChannelSettings};
pub use domain::menu::{COMMAND_MENU, Localized, MenuArgument, MenuCommand};
pub use domain::split::{
    DISCORD_MAX_CHARS, Measure, TELEGRAM_MAX_CHARS, split_message, split_message_by,
};
pub use domain::stream::ReplyStream;
pub use domain::voice_menu::VOICE_MENU;
