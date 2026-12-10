//! A tokenizer-free token estimate.
//!
//! Each provider tokenizes differently and none ships its tokenizer, so the
//! estimate only has to be close enough to decide when to summarize or trim.
//! English text averages about four characters per token; Cyrillic and other
//! non-ASCII scripts split finer, about two and a half.

use crate::domain::message::Message;

/// Tokens a provider adds around every message (role, separators).
const PER_MESSAGE: usize = 4;

/// Estimated tokens of a piece of text.
pub fn estimate_text(text: &str) -> usize {
    let (ascii, other) = text.chars().fold((0usize, 0usize), |(a, o), c| {
        if c.is_ascii() { (a + 1, o) } else { (a, o + 1) }
    });
    // Rounded up, so a non-empty text never counts as zero tokens.
    (ascii * 5 + other * 8).div_ceil(20)
}

/// Estimated prompt tokens of a conversation, tool calls included.
pub fn estimate_messages(messages: &[Message]) -> usize {
    messages
        .iter()
        .map(|message| {
            let calls: usize = message
                .tool_calls
                .iter()
                .map(|call| estimate_text(&call.name) + estimate_text(&call.arguments.to_string()))
                .sum();
            PER_MESSAGE + estimate_text(&message.content) + calls
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::message::Role;

    #[test]
    fn cyrillic_counts_denser_than_latin() {
        assert_eq!(estimate_text(""), 0);
        assert_eq!(estimate_text("abcd"), 1);
        assert_eq!(estimate_text("hello world, how are you?"), 7);
        assert_eq!(estimate_text("привет, как дела?"), 7);
        let history = [Message::text(Role::User, "abcd")];
        assert_eq!(estimate_messages(&history), PER_MESSAGE + 1);
    }
}
