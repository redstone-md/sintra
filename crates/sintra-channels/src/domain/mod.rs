//! Channels domain model.

pub mod addressing;
pub mod caps;
pub mod channel;
pub mod event;
pub mod factory;
#[cfg(any(feature = "telegram", feature = "discord"))]
pub(crate) mod members;
pub mod split;
