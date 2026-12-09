//! Cuts a long reply into messages a platform accepts.

/// Telegram's limit for one message, in characters.
pub const TELEGRAM_MAX_CHARS: usize = 4096;
/// Discord's limit for one message, in characters.
pub const DISCORD_MAX_CHARS: usize = 2000;

/// Splits `text` into parts of at most `max_chars` characters. A cut prefers
/// the last paragraph break, then line break, then space inside the limit, and
/// falls back to a hard cut between characters, so UTF-8 is never broken.
/// Whitespace at the cuts is dropped and empty parts are skipped.
pub fn split_message(text: &str, max_chars: usize) -> Vec<String> {
    let max_chars = max_chars.max(1);
    let mut parts = Vec::new();
    let mut rest = text.trim();
    while !rest.is_empty() {
        let Some((limit, _)) = rest.char_indices().nth(max_chars) else {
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
    use super::split_message;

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
}
