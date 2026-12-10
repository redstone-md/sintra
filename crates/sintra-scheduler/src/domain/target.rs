//! Where a job's message goes.

use crate::domain::error::ScheduleError;
use serde::{Deserialize, Serialize};
use sintra_shared::{ChannelId, ConversationId, Origin};
use std::str::FromStr;

/// The delivery a person asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeliverTo {
    /// Where it was asked: the same chat, topic or Discord voice room.
    #[default]
    Here,
    /// A direct message on the platform it was asked on, else on any.
    Dm,
    /// Spoken in the Discord voice room the person is in.
    Voice,
    /// A Telegram message.
    Telegram,
    /// A Discord message.
    Discord,
}

impl DeliverTo {
    /// Every value, as tools list them.
    pub const NAMES: [&str; 5] = ["here", "dm", "voice", "telegram", "discord"];
}

impl FromStr for DeliverTo {
    type Err = ScheduleError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        Ok(match text.trim().to_ascii_lowercase().as_str() {
            "" | "here" => Self::Here,
            "dm" => Self::Dm,
            "voice" => Self::Voice,
            "telegram" => Self::Telegram,
            "discord" => Self::Discord,
            other => {
                return Err(ScheduleError::Invalid(format!(
                    "deliver_to must be one of {}, not {other:?}",
                    Self::NAMES.join(", ")
                )));
            }
        })
    }
}

/// Where a request was made: the chat, the sender's account and, for
/// speech, the opaque route of the voice room. Empty for the dashboard and
/// the CLI.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Spot {
    /// The channel, such as `telegram`.
    pub channel: Option<ChannelId>,
    /// The chat or voice channel inside it.
    pub conversation: Option<ConversationId>,
    /// The sender's platform user id.
    pub sender: Option<String>,
    /// The voice room's reply route, for requests that were spoken.
    pub voice: Option<String>,
}

impl From<Option<&Origin>> for Spot {
    fn from(origin: Option<&Origin>) -> Self {
        origin.map_or_else(Self::default, |o| Self {
            channel: Some(o.channel.clone()),
            conversation: Some(o.conversation.clone()),
            sender: Some(o.sender.clone()),
            voice: o.voice.clone(),
        })
    }
}

impl Spot {
    /// The chat the request came from, for turns that act there; `None`
    /// for the dashboard and the CLI.
    pub fn origin(&self) -> Option<Origin> {
        match (&self.channel, &self.conversation, &self.sender) {
            (Some(channel), Some(conversation), Some(sender)) => Some(Origin {
                channel: channel.clone(),
                conversation: conversation.clone(),
                sender: sender.clone(),
                voice: self.voice.clone(),
            }),
            _ => None,
        }
    }
}

/// One way to reach a person, tried in order until one works.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Route {
    /// A message in a chat, group or topic.
    Chat {
        /// The channel.
        channel: ChannelId,
        /// The chat.
        conversation: ConversationId,
    },
    /// A direct message to a platform account.
    Direct {
        /// The channel.
        channel: ChannelId,
        /// The platform user id.
        user: String,
    },
    /// Spoken in a Discord voice room with a chime first.
    Voice {
        /// The channel, `discord`.
        channel: ChannelId,
        /// The room the request was spoken in; `None` finds the room `user` is in.
        room: Option<String>,
        /// The Discord user it is for.
        user: String,
    },
}

impl Route {
    /// Whether the message is spoken rather than written.
    pub fn is_spoken(&self) -> bool {
        matches!(self, Self::Voice { .. })
    }
}
