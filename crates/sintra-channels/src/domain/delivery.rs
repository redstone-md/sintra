//! Addresses for messages nobody replied to: a direct message to a user and
//! an announcement spoken in a voice room. The scheduler's deliveries use
//! them; adapters read them in `send`.

use sintra_shared::ConversationId;

/// Conversation id prefix of a direct message to a platform user id.
const DIRECT_PREFIX: &str = "user:";
/// Reply handle prefix asking for a spoken announcement with a chime.
const ANNOUNCE_PREFIX: &str = "announce:";

/// The conversation of a direct message to `user`. Telegram's private chat
/// id is the user id; Discord opens the DM channel first.
pub fn direct_conversation(user: &str) -> ConversationId {
    ConversationId::new(format!("{DIRECT_PREFIX}{user}"))
}

/// The user a direct-message conversation is for.
pub fn direct_user(conversation: &ConversationId) -> Option<&str> {
    conversation.as_str().strip_prefix(DIRECT_PREFIX)
}

/// The reply handle of an announcement: spoken in the voice room `room`
/// (a voice reply handle) if given, else in the room `user` is in.
pub fn announce_handle(room: Option<&str>, user: &str) -> String {
    match room {
        Some(room) => format!("{ANNOUNCE_PREFIX}{room}"),
        None => format!("{ANNOUNCE_PREFIX}{DIRECT_PREFIX}{user}"),
    }
}

/// Where an announcement handle points.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Announce<'a> {
    /// The voice room of a reply handle.
    Room(&'a str),
    /// Whichever room the user is in.
    User(&'a str),
}

/// Reads an announcement handle.
pub fn parse_announce(handle: &str) -> Option<Announce<'_>> {
    let rest = handle.strip_prefix(ANNOUNCE_PREFIX)?;
    Some(match rest.strip_prefix(DIRECT_PREFIX) {
        Some(user) => Announce::User(user),
        None => Announce::Room(rest),
    })
}

#[cfg(test)]
mod tests {
    use super::{Announce, announce_handle, direct_conversation, direct_user, parse_announce};

    #[test]
    fn addresses_round_trip() {
        assert_eq!(direct_user(&direct_conversation("42")), Some("42"));
        let room = announce_handle(Some("voice:1:2:3"), "3");
        assert_eq!(parse_announce(&room), Some(Announce::Room("voice:1:2:3")));
        let user = announce_handle(None, "3");
        assert_eq!(parse_announce(&user), Some(Announce::User("3")));
        assert_eq!(parse_announce("voice:1:2:3"), None);
    }
}
