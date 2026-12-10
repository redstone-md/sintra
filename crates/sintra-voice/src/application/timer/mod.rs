//! Timer phrases answered without the LLM: "поставь таймер на 5 минут",
//! "таймер на полчаса", "сколько осталось на таймере", "отмени таймер",
//! "set a timer for 10 minutes". Each language is a [`TimerLexicon`]; one
//! engine reads any of them.

mod en;
mod lexicon;
mod ru;

pub use lexicon::{TimerLexicon, Unit};

use crate::domain::normalize::normalize;
use crate::domain::numbers::{first_number, is_number};
use crate::domain::timer::TimerIntent;
use sintra_shared::Locale;

/// Reads timer phrases in Russian and English.
#[derive(Debug, Clone, Copy, Default)]
pub struct TimerGrammar;

impl TimerGrammar {
    /// The timer request in `text`, typed or transcribed, or `None`. A phrase
    /// needs the word "timer" (or "засеки"); setting one also needs a
    /// duration, so "поставь таймер" alone goes to the agent.
    pub fn parse(&self, text: &str) -> Option<TimerIntent> {
        let text = normalize(text);
        let tokens: Vec<&str> = text.split([' ', '-']).filter(|t| !t.is_empty()).collect();
        let (first, second) = match Locale::detect(&text) {
            Locale::Ru => (&ru::LEXICON, &en::LEXICON),
            Locale::En => (&en::LEXICON, &ru::LEXICON),
        };
        Reader {
            lx: first,
            tokens: &tokens,
        }
        .intent()
        .or_else(|| {
            Reader {
                lx: second,
                tokens: &tokens,
            }
            .intent()
        })
    }
}

/// One lexicon over one phrase.
struct Reader<'a> {
    lx: &'static TimerLexicon,
    tokens: &'a [&'a str],
}

impl Reader<'_> {
    fn intent(&self) -> Option<TimerIntent> {
        let lx = self.lx;
        let names_timer = self.tokens.iter().any(|t| self.is_timer(t));
        if !names_timer && !self.tokens.iter().any(|t| lx.start.contains(t)) {
            return None;
        }
        if names_timer && self.tokens.iter().any(|t| lx.cancel.contains(t)) {
            return Some(TimerIntent::Cancel {
                name: self.name(self.tokens),
            });
        }
        if names_timer && self.tokens.iter().any(|t| lx.remaining.contains(t)) {
            return Some(TimerIntent::Remaining);
        }
        let (start, end, seconds) = self.duration()?;
        let name = self
            .named_after(&self.tokens[end..])
            .or_else(|| self.name(&self.tokens[..start]));
        Some(TimerIntent::Set { seconds, name })
    }

    fn is_timer(&self, token: &str) -> bool {
        self.lx.timer.iter().any(|stem| token.starts_with(stem))
    }

    fn unit(&self, token: Option<&&str>) -> Option<u64> {
        let token = token?;
        self.lx
            .units
            .iter()
            .find(|u| u.stems.iter().any(|stem| token.starts_with(stem)))
            .map(|u| u.seconds)
    }

    /// The first run of duration parts: `(start, end, seconds)`.
    fn duration(&self) -> Option<(usize, usize, u64)> {
        let (mut i, mut start, mut end, mut total) = (0, None, 0, 0);
        while i < self.tokens.len() {
            if let Some((seconds, used)) = self.part(i) {
                start.get_or_insert(i);
                total += seconds;
                i += used;
                end = i;
            } else if start.is_some() && self.lx.and.contains(&self.tokens[i]) {
                i += 1;
            } else if start.is_some() {
                break;
            } else {
                i += 1;
            }
        }
        start.filter(|_| total > 0).map(|s| (s, end, total))
    }

    /// One duration part at `i`: seconds and tokens used.
    fn part(&self, i: usize) -> Option<(u64, usize)> {
        let (lx, tokens) = (self.lx, self.tokens);
        let token = tokens[i];
        if let Some((_, seconds)) = lx.whole.iter().find(|(w, _)| *w == token) {
            return Some((*seconds, 1));
        }
        if lx.one_and_half.contains(&token) {
            return self.unit(tokens.get(i + 1)).map(|u| (u * 3 / 2, 2));
        }
        if lx.half.contains(&token) {
            let skip = usize::from(tokens.get(i + 1).is_some_and(|t| lx.one.contains(t)));
            return self
                .unit(tokens.get(i + 1 + skip))
                .map(|u| (u / 2, 2 + skip));
        }
        if lx.one.contains(&token) {
            let unit = self.unit(tokens.get(i + 1))?;
            return Some((
                unit + self.and_a_half(i + 2, unit),
                2 + self.half_len(i + 2),
            ));
        }
        if is_number(token) {
            let digits = tokens[i..].iter().take_while(|t| is_number(t)).count();
            let unit = self.unit(tokens.get(i + digits))?;
            let n = u64::from(first_number(&tokens[i..i + digits])?);
            let used = digits + 1;
            return Some((
                n * unit + self.and_a_half(i + used, unit),
                used + self.half_len(i + used),
            ));
        }
        // A bare unit after "на" or "for": "таймер на минуту", "timer for an hour".
        let unit = self.unit(Some(&token))?;
        (i > 0 && lx.filler.contains(&tokens[i - 1]) && !self.is_timer(tokens[i - 1])).then_some((
            unit + self.and_a_half(i + 1, unit),
            1 + self.half_len(i + 1),
        ))
    }

    /// Tokens of "and a half" at `i`, or 0.
    fn half_len(&self, i: usize) -> usize {
        let lx = self.lx;
        let rest = &self.tokens[i.min(self.tokens.len())..];
        match rest {
            [and, one, half, ..]
                if lx.and.contains(and) && lx.one.contains(one) && lx.half.contains(half) =>
            {
                3
            }
            _ => 0,
        }
    }

    fn and_a_half(&self, i: usize, unit: u64) -> u64 {
        if self.half_len(i) > 0 { unit / 2 } else { 0 }
    }

    /// The name after "called" or "под названием".
    fn named_after(&self, rest: &[&str]) -> Option<String> {
        let text = rest.join(" ");
        self.lx.named.iter().find_map(|phrase| {
            let at = text.find(phrase)?;
            let name = text[at + phrase.len()..].trim();
            (!name.is_empty()).then(|| name.to_owned())
        })
    }

    /// The words left after dropping the timer word, verbs and fillers.
    fn name(&self, tokens: &[&str]) -> Option<String> {
        let lx = self.lx;
        let words: Vec<&str> = tokens
            .iter()
            .copied()
            .filter(|t| {
                !self.is_timer(t)
                    && !lx.filler.contains(t)
                    && !lx.cancel.contains(t)
                    && !lx.start.contains(t)
                    && !is_number(t)
                    && self.unit(Some(t)).is_none()
            })
            .collect();
        (!words.is_empty()).then(|| words.join(" "))
    }
}

#[cfg(test)]
mod tests;
