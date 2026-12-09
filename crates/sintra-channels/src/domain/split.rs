//! Cuts a long reply into messages a platform accepts.

/// Telegram's limit for one message, in UTF-16 code units ([`Measure::Utf16`]).
pub const TELEGRAM_MAX_CHARS: usize = 4096;
/// Discord's limit for one message, in characters.
pub const DISCORD_MAX_CHARS: usize = 2000;

/// How a platform counts the length of a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    /// Unicode scalar values, as Discord counts.
    Chars,
    /// UTF-16 code units, as Telegram counts: an emoji outside the Basic
    /// Multilingual Plane counts twice.
    Utf16,
}

impl Measure {
    fn of(self, c: char) -> usize {
        match self {
            Self::Chars => 1,
            Self::Utf16 => c.len_utf16(),
        }
    }

    /// Byte offset of the longest prefix of `text` within `max` units, or
    /// `None` when all of it fits.
    fn limit(self, text: &str, max: usize) -> Option<usize> {
        let mut used = 0;
        for (at, c) in text.char_indices() {
            used += self.of(c);
            if used > max {
                // A first character wider than the limit still goes out alone.
                return Some(if at == 0 { c.len_utf8() } else { at });
            }
        }
        None
    }
}

/// Splits `text` into parts of at most `max_chars` characters; see
/// [`split_message_by`].
pub fn split_message(text: &str, max_chars: usize) -> Vec<String> {
    split_message_by(text, max_chars, Measure::Chars)
}

/// Splits `text` into parts of at most `max` units of `measure`. A cut prefers
/// the last paragraph break, then line break, then space inside the limit, and
/// falls back to a hard cut between characters, so UTF-8 is never broken.
/// Whitespace at the cuts is dropped and empty parts are skipped.
pub fn split_message_by(text: &str, max: usize, measure: Measure) -> Vec<String> {
    let max = max.max(1);
    let mut parts = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let Some(limit) = measure.limit(rest, max) else {
            parts.push(rest.to_owned());
            break;
        };
        let window = &rest[..limit];
        let cut = ["\n\n", "\n", " "]
            .iter()
            .find_map(|sep| window.rfind(sep).filter(|&at| at > 0))
            .unwrap_or(limit);
        parts.push(rest[..cut].trim_end().to_owned());
        rest = rest[cut..].trim_start();
    }
    parts.retain(|p| !p.is_empty());
    parts
}

#[cfg(test)]
mod tests {
    use super::{Measure, split_message, split_message_by};

    #[test]
    fn cuts_at_the_best_boundary_and_never_inside_a_character() {
        let text = "Первый абзац.\n\nВторая строка\nтретья строка";
        assert_eq!(
            split_message(text, 20),
            ["Первый абзац.", "Вторая строка", "третья строка"]
        );
        assert_eq!(split_message("ёёёёё", 2), ["ёё", "ёё", "ё"]);
        assert_eq!(split_message("short", 4096), ["short"]);
        assert!(split_message("   ", 10).is_empty());
        let parts = split_message(&"слово ".repeat(1000), 2000);
        assert!(parts.iter().all(|p| p.chars().count() <= 2000));
        assert_eq!(parts.join(" "), "слово ".repeat(1000).trim());
    }

    #[test]
    fn telegram_parts_fit_in_utf16_units() {
        let text = format!("{} {}", "a".repeat(3000), "😀".repeat(1100));
        let parts = split_message_by(&text, 4096, Measure::Utf16);
        assert!(parts.len() > 1, "4100 chars but 5200 UTF-16 units");
        assert!(parts.iter().all(|p| p.encode_utf16().count() <= 4096));
        assert_eq!(parts.concat().replace(' ', ""), text.replace(' ', ""));
        assert_eq!(split_message_by("😀😀", 1, Measure::Utf16), ["😀", "😀"]);
    }
}
