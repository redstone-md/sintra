//! How sure Sintra is about who is speaking.

use serde::{Deserialize, Serialize};

/// Confidence in a principal's identity, ordered from weakest to strongest.
///
/// A Discord voice packet is bound to a user id by the voice gateway, so it is
/// [`Assurance::Account`]. A smart speaker only knows which room it is in, so it
/// is [`Assurance::Room`]; sensitive tools then need confirmation elsewhere.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Assurance {
    /// Only the location is known, such as a speaker in the kitchen.
    Room,
    /// A voiceprint matched an enrolled speaker.
    Voiceprint,
    /// A platform account id: Discord, Telegram or Slack user.
    Account,
}
