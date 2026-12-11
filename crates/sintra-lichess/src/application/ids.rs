//! Values that go into Lichess URLs, checked before they do.

use crate::domain::error::LichessError;

/// Reasons Lichess accepts for declining a challenge.
pub const DECLINE_REASONS: [&str; 11] = [
    "generic",
    "later",
    "tooFast",
    "tooSlow",
    "timeControl",
    "rated",
    "casual",
    "standard",
    "variant",
    "noBot",
    "onlyBot",
];

/// A game or challenge id: 8 to 12 letters and digits (a game's full id
/// with the player suffix is 12).
pub fn checked_id(id: &str) -> Result<&str, LichessError> {
    let id = id.trim();
    let ok = (8..=12).contains(&id.len()) && id.chars().all(|c| c.is_ascii_alphanumeric());
    if ok {
        Ok(id)
    } else {
        Err(LichessError::Invalid(format!(
            "{id:?} is not a Lichess game or challenge id"
        )))
    }
}

/// A decline reason Lichess knows.
pub fn checked_reason(reason: &str) -> Result<&str, LichessError> {
    DECLINE_REASONS
        .iter()
        .find(|known| known.eq_ignore_ascii_case(reason.trim()))
        .copied()
        .ok_or_else(|| {
            LichessError::Invalid(format!(
                "reason must be one of {}",
                DECLINE_REASONS.join(", ")
            ))
        })
}
