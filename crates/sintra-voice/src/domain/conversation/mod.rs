//! A conversation with the people in a voice room: who may go on talking
//! without the name, the sticky chat mode, interruptions, and the short
//! phrases that steer them.
//!
//! Pure state over [`Instant`](std::time::Instant)s the caller passes in;
//! the Discord room drives it, and the tests drive it with made-up times.

mod cues;
mod notice;
mod policy;
mod state;

pub use cues::{Cue, is_filler, is_hush, is_speech};
pub use notice::ConversationNotice;
pub use policy::{BargeInScope, ConversationPolicy, FollowUpScope};
pub use state::Conversation;
