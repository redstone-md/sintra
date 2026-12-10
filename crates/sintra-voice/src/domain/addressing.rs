//! Decides whether an utterance was addressed to Sintra by name and strips the name.

use crate::domain::name_forms::{call_forms, case_forms};
use crate::domain::normalize::normalize;

/// Spellings recognizers produce for the name in the nominative, in both languages.
const DEFAULT_NAMES: &[&str] = &["синтра", "сентра", "sintra", "cintra", "centra"];

/// Inflected forms: "про Синтру", "Синтре". They also occur as ordinary words in a
/// request, so they never address Sintra at the bare end of a phrase.
const DEFAULT_INFLECTED: &[&str] = &["синтру", "синтре", "синтры", "синтрой"];

/// Calls that may precede the name: "эй, Синтра", "алё, Вася", "hey Sintra".
const CALLS: &[&str] = &[
    "эй",
    "окей",
    "ок",
    "слушай",
    "слышь",
    "але",
    "алло",
    "алле",
    "йо",
    "hey",
    "ok",
    "okay",
    "yo",
];

/// Punctuation that sets a name off from the rest of a typed phrase.
const SEPARATORS: &[char] = &[',', ';', ':', '!', '?', '.', '…', '—', '–', '(', ')'];

/// An utterance after addressing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Addressed {
    /// Whether the phrase called Sintra by name.
    pub by_name: bool,
    /// Normalized text without the call and the name.
    pub text: String,
}

/// Name matcher. Names are configurable because a user may rename the assistant.
///
/// The name addresses Sintra when it is
/// - at the start, after an optional call: "Синтра, включи джаз", "эй синтра стоп";
/// - set off by punctuation anywhere: "включи, Синтра, джаз", "play jazz, Sintra";
/// - the bare last word in the nominative: "включи джаз синтра".
///
/// Speech transcripts carry no commas, so there only the first and last rules apply.
/// The last rule skips inflected forms because "включи песню про синтру" is a
/// request about the name, not a call.
#[derive(Debug, Clone)]
pub struct Addressing {
    names: Vec<String>,
    inflected: Vec<String>,
}

impl Default for Addressing {
    fn default() -> Self {
        let owned = |list: &[&str]| list.iter().map(|n| n.to_string()).collect();
        Self::new(owned(DEFAULT_NAMES)).with_inflected(owned(DEFAULT_INFLECTED))
    }
}

impl Addressing {
    /// Creates a matcher for the given nominative name spellings, normalized.
    /// Russian names also answer to their colloquial calls ("Вася" to
    /// "Васян") and know their case forms ("Васю").
    pub fn new(names: Vec<String>) -> Self {
        let given: Vec<String> = names.iter().map(|n| normalize(n)).collect();
        let derived = given.iter().flat_map(|n| call_forms(n));
        let inflected: Vec<String> = given.iter().flat_map(|n| case_forms(n)).collect();
        Self {
            names: unique(given.iter().cloned().chain(derived)),
            inflected: unique(inflected),
        }
    }

    /// Adds inflected forms that address only at the start or set off by punctuation.
    pub fn with_inflected(mut self, forms: Vec<String>) -> Self {
        let known = std::mem::take(&mut self.inflected);
        self.inflected = unique(known.into_iter().chain(forms.iter().map(|n| normalize(n))));
        self
    }

    /// Normalizes the utterance and strips the call and the name.
    pub fn resolve(&self, utterance: &str) -> Addressed {
        let mut segments: Vec<String> = utterance
            .replace(" - ", ",")
            .split(SEPARATORS)
            .map(normalize)
            .filter(|s| !s.is_empty())
            .collect();
        let text = segments.join(" ");
        let mut tokens: Vec<&str> = text.split(' ').filter(|t| !t.is_empty()).collect();
        // A leading "'s" is the tail of a word the recognizer cut off
        // ("okay sintra" heard as "'s centra"); it never carries meaning.
        let cut = tokens.iter().take_while(|t| t.starts_with('\'')).count();
        let first_name = cut + usize::from(tokens.get(cut).is_some_and(|t| CALLS.contains(t)));
        if tokens
            .get(first_name)
            .is_some_and(|t| self.is_any_form(t) || self.is_near_name(t))
        {
            tokens.drain(..=first_name);
            return Self::addressed(tokens.join(" "));
        }
        if let Some(at) = segments.iter().skip(1).position(|s| self.is_set_off(s)) {
            segments.remove(at + 1);
            return Self::addressed(segments.join(" "));
        }
        if tokens
            .last()
            .is_some_and(|t| self.names.iter().any(|n| n == t))
        {
            tokens.pop();
            return Self::addressed(tokens.join(" "));
        }
        Addressed {
            by_name: false,
            text,
        }
    }

    fn addressed(text: String) -> Addressed {
        Addressed {
            by_name: true,
            text,
        }
    }

    fn is_set_off(&self, segment: &str) -> bool {
        let name = match segment.split_once(' ') {
            Some((call, name)) if CALLS.contains(&call) => name,
            _ => segment,
        };
        self.is_any_form(name)
    }

    /// Whether `token` is a nominative spelling of the name.
    pub(super) fn is_name(&self, token: &str) -> bool {
        self.names.iter().any(|n| n == token)
    }

    /// The nominative spellings of the name, normalized.
    pub(super) fn names(&self) -> &[String] {
        &self.names
    }

    pub(super) fn is_any_form(&self, token: &str) -> bool {
        self.names.iter().chain(&self.inflected).any(|n| n == token)
    }

    /// One letter off a name of at least [`NEAR_MIN_CHARS`] letters, with
    /// the same first letter. Small recognizers biased toward the name still
    /// write "синтера" or "синтраф"; a looser match would take ordinary
    /// words such as "центра", so only the start of a phrase gets this leeway.
    fn is_near_name(&self, token: &str) -> bool {
        token.chars().count() >= NEAR_MIN_CHARS
            && self
                .names
                .iter()
                .any(|n| n.chars().next() == token.chars().next() && one_edit_apart(n, token))
    }
}

/// The forms in first-seen order without repeats.
fn unique(forms: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut seen = Vec::new();
    for form in forms {
        if !seen.contains(&form) {
            seen.push(form);
        }
    }
    seen
}

/// Shortest name that may match with one letter off; shorter names would
/// collide with common words.
const NEAR_MIN_CHARS: usize = 5;

/// Whether `a` becomes `b` by one insertion, deletion or substitution.
fn one_edit_apart(a: &str, b: &str) -> bool {
    let a: Vec<char> = a.chars().collect();
    let b: Vec<char> = b.chars().collect();
    let (short, long) = if a.len() <= b.len() { (a, b) } else { (b, a) };
    if long.len() - short.len() > 1 {
        return false;
    }
    let prefix = short.iter().zip(&long).take_while(|(x, y)| x == y).count();
    if prefix == short.len() {
        return true;
    }
    // Past the first difference the rest must match: after skipping one
    // letter in the longer word, or one in each for a substitution.
    let rest_short = if short.len() == long.len() {
        prefix + 1
    } else {
        prefix
    };
    short[rest_short..] == long[prefix + 1..]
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
        assert_eq!(a.resolve("включи, Синтра, джаз").text, "включи джаз");
        assert_eq!(a.resolve("включи джаз синтра").text, "включи джаз");
        assert_eq!(a.resolve("Синтра - стоп").text, "стоп");
    }

    #[test]
    fn a_name_one_letter_off_counts_only_at_the_start() {
        let a = Addressing::default();
        assert_eq!(a.resolve("синтера включи джаз").text, "включи джаз");
        assert!(a.resolve("синтраф стоп").by_name);
        assert!(!a.resolve("центра нет").by_name);
        assert!(!a.resolve("синтез речи").by_name);
        assert!(!a.resolve("включи джаз синтера").by_name);
        // How the English recognizer spells the name.
        assert_eq!(a.resolve("centra play some jazz").text, "play some jazz");
        assert_eq!(a.resolve("'s centra play some jazz").text, "play some jazz");
    }

    /// "але васян" was ignored with "вася" in the names: the colloquial form
    /// and the call before it were both unknown.
    #[test]
    fn a_custom_name_answers_to_its_colloquial_forms() {
        let a = Addressing::new(vec!["Вася".into(), "Алиса".into()]);
        assert_eq!(
            a.resolve_spoken("але васян включи джаз").text,
            "включи джаз"
        );
        assert!(a.resolve_spoken("але васян").by_name);
        assert!(a.resolve_spoken("алис стоп").by_name);
        assert!(!a.resolve_spoken("включи песню про васю").by_name);
    }

    #[test]
    fn ordinary_talk_is_not_addressed() {
        let a = Addressing::default();
        assert!(!a.resolve("включи свет в коридоре").by_name);
        let r = a.resolve("включи песню про синтру");
        assert!(!r.by_name);
        assert_eq!(r.text, "включи песню про синтру");
    }
}
