//! Strongly typed identifiers, so a user id is never passed where a channel id is expected.

use serde::{Deserialize, Serialize};
use std::fmt;

macro_rules! string_id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(String);

        impl $name {
            /// Wraps a raw identifier.
            pub fn new(raw: impl Into<String>) -> Self {
                Self(raw.into())
            }

            /// The raw identifier.
            pub fn as_str(&self) -> &str {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str(&self.0)
            }
        }
    };
}

string_id!(
    /// A person or device Sintra knows, independent of the channel they use.
    PrincipalId
);
string_id!(
    /// A configured channel instance, such as `discord` or `telegram-family`.
    ChannelId
);
string_id!(
    /// A conversation inside a channel: a DM, a text channel, a thread or a voice room.
    ConversationId
);

/// Key of one agent session: which channel, which conversation, and for DMs which peer.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SessionKey {
    /// Channel the session belongs to.
    pub channel: ChannelId,
    /// Conversation inside the channel.
    pub conversation: ConversationId,
    /// Set for per-peer sessions; `None` for shared rooms such as a voice channel.
    pub peer: Option<PrincipalId>,
}
