//! Decides whether an utterance was addressed to Sintra by name and strips the name.

use crate::domain::normalize::normalize;

/// Spellings recognizers produce for the name, in both languages.
const DEFAULT_NAMES: &[&str] = &[
    "синтра",
    "синтру",
    "синтре",
    "синтры",
    "синтрой",
    "сентра",
    "sintra",
    "cintra",
];

/// Calls that may precede the name: "эй, Синтра", "hey Sintra".
const CALLS: &[&str] = &["эй", "окей", "ок", "слушай", "hey", "ok", "okay"];

/// An utterance after addressing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addressed {
    /// Whether the name was spoken at the start or the end.
    pub by_name: bool,
    /// Normalized text without the call and the name.
    pub text: String,
}

/// Name matcher. Names are configurable because a user may rename the assistant.
#[derive(Debug, Clone)]
pub struct Addressing {
    names: Vec<String>,
}

impl Default for Addressing {
    fn default() -> Self {
        Self::new(DEFAULT_NAMES.iter().map(|n| n.to_string()).collect())
    }
}

impl Addressing {
    /// Creates a matcher for the given name spellings, normalized.
    pub fn new(names: Vec<String>) -> Self {
        Self {
            names: names.iter().map(|n| normalize(n)).collect(),
        }
    }

    /// Normalizes the utterance and strips a leading call plus name, or a trailing name.
    pub fn resolve(&self, utterance: &str) -> Addressed {
        let text = normalize(utterance);
        let mut tokens: Vec<&str> = text.split(' ').filter(|t| !t.is_empty()).collect();
        let mut by_name = false;
        let first_name = usize::from(tokens.first().is_some_and(|t| CALLS.contains(t)));
        if tokens.get(first_name).is_some_and(|t| self.is_name(t)) {
            tokens.drain(..=first_name);
            by_name = true;
        } else if tokens.last().is_some_and(|t| self.is_name(t)) {
            tokens.pop();
            by_name = true;
        }
        Addressed {
            by_name,
            text: tokens.join(" "),
        }
    }

    fn is_name(&self, token: &str) -> bool {
        self.names.iter().any(|n| n == token)
    }
}

#[cfg(test)]
mod tests {
    use super::Addressing;

    #[test]
    fn strips_the_name_in_either_position() {
        let a = Addressing::default();
        let r = a.resolve("Эй, Синтра, включи джаз!");
        assert!(r.by_name);
        assert_eq!(r.text, "включи джаз");
        assert_eq!(a.resolve("play some jazz, Sintra").text, "play some jazz");
    }

    #[test]
    fn ordinary_talk_is_not_addressed() {
        let r = Addressing::default().resolve("включи свет в коридоре");
        assert!(!r.by_name);
    }
}
