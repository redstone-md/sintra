//! Addressing for speech transcripts, which are looser than typed text: the
//! recognizer may glue the name to the next word ("синтратест"), and voice
//! activity detection may merge chatter and a call to the assistant into one
//! run-on utterance ("... не ставить синтра тест").

use crate::domain::addressing::{Addressed, Addressing};
use crate::domain::normalize::normalize;

/// Shortest remainder split off a glued name: "синтратест" is the name and
/// "тест", but a shorter tail is usually a case ending.
const GLUED_MIN_CHARS: usize = 2;

/// Case endings after the name; "синтрой" is an inflected name, not a call.
const CASE_ENDINGS: &[&str] = &["ой", "ою", "ей", "ею", "ам", "ах", "ами", "ов"];

/// Starts of diminutive suffixes: "синтрашка", "синтруля" talk about the
/// assistant rather than call it, so they are never split.
const DIMINUTIVES: &[&str] = &["ш", "ноч", "чк", "ул", "ус"];

/// Ordinary words that begin with a spelling of the name.
const NOT_GLUED: &[&str] = &["central"];

impl Addressing {
    /// Like [`resolve`](Self::resolve), for a speech transcript. Two more
    /// rules apply:
    /// - a word that starts with a nominative name followed by at least
    ///   [`GLUED_MIN_CHARS`] letters is split ("синтратест" is "синтра тест"),
    ///   except for diminutives and case endings;
    /// - the name as a standalone word anywhere in the phrase addresses the
    ///   assistant, and the request is what follows its last occurrence
    ///   ("это пробел не ставить синтра тест" asks "тест").
    ///
    /// Typed messages do not get these rules: there the writer chose the
    /// spacing and punctuation.
    pub fn resolve_spoken(&self, transcript: &str) -> Addressed {
        let tokens: Vec<String> = normalize(transcript)
            .split(' ')
            .filter(|t| !t.is_empty())
            .flat_map(|t| self.unglue(t))
            .collect();
        let addressed = self.resolve(&tokens.join(" "));
        if addressed.by_name {
            return addressed;
        }
        match tokens.iter().rposition(|t| self.is_name(t)) {
            Some(at) if at + 1 < tokens.len() => Addressed {
                by_name: true,
                text: tokens[at + 1..].join(" "),
            },
            _ => addressed,
        }
    }

    /// The name and the rest of a word the recognizer glued together, or
    /// the word itself.
    fn unglue(&self, token: &str) -> Vec<String> {
        let whole = || vec![token.to_owned()];
        if self.is_any_form(token) || NOT_GLUED.iter().any(|w| token.starts_with(w)) {
            return whole();
        }
        let Some(name) = self
            .names()
            .iter()
            .filter(|n| token.starts_with(n.as_str()))
            .max_by_key(|n| n.len())
        else {
            return whole();
        };
        let rest = &token[name.len()..];
        let glued = rest.chars().count() >= GLUED_MIN_CHARS
            && rest.chars().all(char::is_alphabetic)
            && !CASE_ENDINGS.contains(&rest)
            && !DIMINUTIVES.iter().any(|d| rest.starts_with(d));
        if glued {
            vec![name.clone(), rest.to_owned()]
        } else {
            whole()
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::domain::addressing::Addressing;

    #[test]
    fn a_name_glued_to_the_next_word_is_split() {
        let a = Addressing::default();
        let r = a.resolve_spoken("синтратест");
        assert!(r.by_name);
        assert_eq!(r.text, "тест");
        assert_eq!(a.resolve_spoken("синтравключи джаз").text, "включи джаз");
        // Diminutives and inflected forms are not calls.
        assert!(!a.resolve_spoken("синтрашка включи джаз").by_name);
        assert!(!a.resolve_spoken("поговори с синтрой").by_name);
        assert!(!a.resolve_spoken("centralized logging is nice").by_name);
    }

    #[test]
    fn the_name_inside_a_run_on_phrase_addresses_what_follows_it() {
        let a = Addressing::default();
        let r = a.resolve_spoken("то есть это долбеб решил пробел блять не ставить синтра тест");
        assert!(r.by_name);
        assert_eq!(r.text, "тест");
        assert_eq!(a.resolve_spoken("синтра, включи джаз").text, "включи джаз");
        // A trailing name still addresses the phrase before it.
        assert_eq!(a.resolve_spoken("включи джаз синтра").text, "включи джаз");
        assert!(!a.resolve_spoken("расскажи про синтру что-нибудь").by_name);
        assert!(!a.resolve_spoken("включи свет в коридоре").by_name);
    }
}
