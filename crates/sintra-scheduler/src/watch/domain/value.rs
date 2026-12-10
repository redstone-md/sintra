//! The value a check extracted, kept between checks to detect a change.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::fmt::Write;

/// Characters of a value kept for the note and the dashboard. Changes past
/// it are still noticed through the digest.
pub const PREVIEW_CHARS: usize = 1_500;

/// What one check saw.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Observed {
    /// SHA-256 of the whole normalized value, in hex.
    pub digest: String,
    /// The value's start, cut at [`PREVIEW_CHARS`].
    pub preview: String,
    /// Whether the preview was cut.
    #[serde(default)]
    pub cut: bool,
}

impl Observed {
    /// The observation of `value`. Line ends and surrounding whitespace are
    /// normalized, so a server switching to CRLF is not a change.
    pub fn of(value: &str) -> Self {
        let normalized = value.replace("\r\n", "\n");
        let normalized = normalized.trim();
        let mut digest = String::with_capacity(64);
        for byte in Sha256::digest(normalized.as_bytes()) {
            let _ = write!(digest, "{byte:02x}");
        }
        let cut = normalized.chars().count() > PREVIEW_CHARS;
        Self {
            digest,
            preview: normalized.chars().take(PREVIEW_CHARS).collect(),
            cut,
        }
    }

    /// Whether `other` saw something else.
    pub fn differs(&self, other: &Self) -> bool {
        self.digest != other.digest
    }

    /// The preview with a mark when it was cut.
    pub fn shown(&self) -> String {
        if self.cut {
            format!("{}…", self.preview)
        } else {
            self.preview.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Observed, PREVIEW_CHARS};

    #[test]
    fn only_a_real_change_counts() {
        let before = Observed::of("{\"revision\":4}\r\n");
        assert!(!before.differs(&Observed::of("  {\"revision\":4}\n")));
        assert!(before.differs(&Observed::of("{\"revision\":5}")));
        let long = "a".repeat(PREVIEW_CHARS + 10);
        let mut longer = long.clone();
        longer.push('b');
        assert!(
            Observed::of(&long).differs(&Observed::of(&longer)),
            "past the preview"
        );
        assert!(Observed::of(&long).shown().ends_with('…'));
    }
}
