//! Reading the tags out of a reply: cues for the voice room, plain text for
//! everywhere else.

use super::prosody::{Prosody, Voicing};
use super::tag::Tag;
use std::time::Duration;

/// Longest text between brackets taken for a tag, in characters.
const MAX_TAG: usize = 32;
/// A breath where the voice changes mid-sentence. Without it the new
/// mood starts on the very next syllable, which sounds spliced.
pub const BREATH: Duration = Duration::from_millis(150);

/// One step of a spoken reply.
#[derive(Debug, Clone, PartialEq)]
pub enum Cue {
    /// Text to synthesize, voiced as given.
    Say {
        /// Plain text without tags.
        text: String,
        /// How to voice it.
        prosody: Prosody,
    },
    /// A sound by name: a soundpad sound or a built-in tone.
    Sound(String),
    /// Silence.
    Pause(Duration),
}

/// Reads the clauses of one reply in order. Mood, volume and pace carry
/// over from clause to clause until another tag or `[обычно]` changes them,
/// so the reader lives as long as the reply.
#[derive(Debug, Default)]
pub struct Markup {
    voicing: Voicing,
}

impl Markup {
    /// The cues of one clause. Unknown tags are dropped, never spoken.
    pub fn read(&mut self, clause: &str) -> Vec<Cue> {
        let mut cues = Vec::new();
        let mut said = String::new();
        for piece in pieces(clause) {
            match piece {
                Piece::Text(text) => said.push_str(text),
                Piece::Unknown(_) | Piece::Tag(Tag::Unknown) => said.push(' '),
                Piece::Tag(Tag::Pause(length)) => {
                    self.flush(&mut said, &mut cues);
                    cues.push(Cue::Pause(length));
                }
                Piece::Tag(Tag::Sound(sound)) => {
                    self.flush(&mut said, &mut cues);
                    cues.push(Cue::Sound(sound));
                }
                Piece::Tag(tag) => {
                    let next = voiced(self.voicing, tag);
                    if next != self.voicing {
                        if self.flush(&mut said, &mut cues) {
                            cues.push(Cue::Pause(BREATH));
                        }
                        self.voicing = next;
                    }
                }
            }
        }
        self.flush(&mut said, &mut cues);
        cues
    }

    /// Queues the words said so far; true when there were any.
    fn flush(&self, said: &mut String, cues: &mut Vec<Cue>) -> bool {
        let text = said.split_whitespace().collect::<Vec<_>>().join(" ");
        said.clear();
        // Punctuation left between two tags is not worth a synthesis call.
        let spoken = text.chars().any(char::is_alphanumeric);
        if spoken {
            cues.push(Cue::Say {
                text,
                prosody: self.voicing.prosody(),
            });
        }
        spoken
    }
}

/// The voicing after `tag`.
fn voiced(mut voicing: Voicing, tag: Tag) -> Voicing {
    match tag {
        Tag::Mood(mood) => voicing.mood = mood,
        Tag::Volume(volume) => voicing.volume = volume,
        Tag::Tempo(tempo) => voicing.tempo = tempo,
        Tag::Reset => voicing = Voicing::default(),
        Tag::Pause(_) | Tag::Sound(_) | Tag::Unknown => {}
    }
    voicing
}

/// `text` without the tags, for a reply read on a screen. Brackets that are
/// no tag, such as Markdown links or `[1]`, stay.
pub fn strip(text: &str) -> String {
    let parts = pieces(text);
    if !parts.iter().any(|p| matches!(p, Piece::Tag(_))) {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    for piece in parts {
        let (Piece::Text(part) | Piece::Unknown(part)) = piece else {
            continue;
        };
        let part = if out.is_empty() || out.ends_with(char::is_whitespace) {
            part.trim_start_matches([' ', '\t'])
        } else {
            part
        };
        if part.starts_with([',', '.', '!', '?', ';', ':', '…']) {
            out.truncate(out.trim_end_matches([' ', '\t']).len());
        }
        out.push_str(part);
    }
    out.trim().to_owned()
}

/// A run of a reply between or inside brackets.
#[derive(Debug, PartialEq)]
enum Piece<'a> {
    /// Text, including brackets that do not look like a tag.
    Text(&'a str),
    /// A known tag.
    Tag(Tag),
    /// Something shaped like a tag that is none, such as `[Alex]`.
    Unknown(&'a str),
}

fn pieces(text: &str) -> Vec<Piece<'_>> {
    let mut out = Vec::new();
    let mut from = 0;
    let mut search = 0;
    while let Some(offset) = text[search..].find('[') {
        let open = search + offset;
        search = open + 1;
        let Some((body, end)) = bracket(text, open) else {
            continue;
        };
        let piece = match Tag::parse(body) {
            Some(tag) => Piece::Tag(tag),
            None => Piece::Unknown(&text[open..end]),
        };
        if from < open {
            out.push(Piece::Text(&text[from..open]));
        }
        out.push(piece);
        from = end;
        search = end;
    }
    if from < text.len() {
        out.push(Piece::Text(&text[from..]));
    }
    out
}

/// The body of a tag-shaped bracket at byte `open` and the byte after its
/// `]`; `None` for brackets that hold something else or open a Markdown link.
fn bracket(text: &str, open: usize) -> Option<(&str, usize)> {
    let rest = &text[open + 1..];
    let close = rest.find(']')?;
    let body = &rest[..close];
    let end = open + 1 + close + 1;
    let shaped = body.chars().count() <= MAX_TAG
        && body.trim_start().starts_with(char::is_alphabetic)
        && body
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, ' ' | ':' | '-' | '.' | ',' | '='));
    (shaped && !text[end..].starts_with('(')).then_some((body, end))
}

#[cfg(test)]
#[path = "markup_tests.rs"]
mod tests;
