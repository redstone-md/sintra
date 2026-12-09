//! Decides which group messages are meant for the assistant. Shared by the
//! chat adapters so Telegram and Discord answer in groups by the same rules.

use sintra_voice::Addressing;

/// Punctuation left dangling where a mention was cut out.
const JUNCTION: &[char] = &[',', ';', ':', '—', '–', '-'];

/// Filters group messages: one is for the assistant when it mentions the bot,
/// replies to the bot, or calls the assistant by name. Private chats skip it.
#[derive(Debug, Clone)]
pub struct GroupAddressing {
    names: Addressing,
}

impl GroupAddressing {
    /// Builds the filter from `voice.names`; empty means the built-in names.
    pub fn new(names: &[String]) -> Self {
        let names = if names.is_empty() {
            Addressing::default()
        } else {
            Addressing::new(names.to_vec())
        };
        Self { names }
    }

    /// Returns the text to pass to the agent with the mention or the name
    /// removed, or `None` when the message is not for the assistant.
    /// `mentions` are the platform's spellings of a mention of the bot, such
    /// as `@sintra_bot` or `<@123>`, matched without regard to ASCII case.
    pub fn accept(&self, text: &str, mentions: &[String], replies_to_bot: bool) -> Option<String> {
        let unmentioned = strip_mentions(text, mentions);
        if unmentioned.is_some() || replies_to_bot {
            return Some(unmentioned.unwrap_or_else(|| text.trim().to_owned()));
        }
        self.names.strip_typed(text)
    }

    /// Text of a private message: every message is for the assistant, but a
    /// mention of the bot carries no meaning for the agent.
    pub fn direct(&self, text: &str, mentions: &[String]) -> String {
        strip_mentions(text, mentions).unwrap_or_else(|| text.trim().to_owned())
    }
}

/// Removes every mention, or returns `None` when there is none.
fn strip_mentions(text: &str, mentions: &[String]) -> Option<String> {
    let lower = text.to_ascii_lowercase();
    let mut cuts: Vec<(usize, usize)> = mentions
        .iter()
        .filter(|m| !m.is_empty())
        .flat_map(|m| {
            let m = m.to_ascii_lowercase();
            lower
                .match_indices(&m)
                .map(|(at, found)| (at, at + found.len()))
                .filter(|&(_, end)| !continues_name(&lower[end..]))
                .collect::<Vec<_>>()
        })
        .collect();
    if cuts.is_empty() {
        return None;
    }
    cuts.sort_unstable();
    let mut pieces = Vec::new();
    let mut from = 0;
    for (start, end) in cuts {
        if start >= from {
            pieces.push(&text[from..start]);
            from = end;
        }
    }
    pieces.push(&text[from..]);
    let joined = pieces
        .iter()
        .map(|p| p.trim_matches(|c: char| c == ' ' || c == '\t'))
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    Some(
        joined
            .trim_matches(|c: char| c.is_whitespace() || JUNCTION.contains(&c))
            .to_owned(),
    )
}

/// Whether a match is only the start of a longer handle, like `@sintra_bot2`.
fn continues_name(rest: &str) -> bool {
    rest.chars()
        .next()
        .is_some_and(|c| c.is_alphanumeric() || c == '_')
}

#[cfg(test)]
mod tests {
    use super::GroupAddressing;

    #[test]
    fn answers_mentions_replies_and_names_only() {
        let group = GroupAddressing::new(&[]);
        let at = ["@Sintra_Bot".to_owned()];
        assert_eq!(
            group
                .accept("@sintra_bot, what's the time?", &at, false)
                .as_deref(),
            Some("what's the time?")
        );
        assert_eq!(
            group
                .accept("ask @SINTRA_BOT about it", &at, false)
                .as_deref(),
            Some("ask about it")
        );
        assert_eq!(group.accept("ping @sintra_bot2", &at, false), None);
        assert_eq!(group.accept("Sure.", &at, true).as_deref(), Some("Sure."));
        assert_eq!(
            group.accept("Синтра, который час?", &at, false).as_deref(),
            Some("который час?")
        );
        assert_eq!(group.accept("обычный разговор", &at, false), None);
        let renamed = GroupAddressing::new(&["Мира".to_owned()]);
        assert_eq!(renamed.accept("Синтра, привет", &at, false), None);
        assert_eq!(
            renamed.accept("Мира, привет", &at, false).as_deref(),
            Some("привет")
        );
    }
}
