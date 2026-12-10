//! One sound of the soundpad as its index records it.

use serde::{Deserialize, Serialize};

/// Where a sound came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SourceKind {
    /// A file uploaded from the dashboard.
    Upload,
    /// myinstants.com, a soundboard of user uploads.
    MyInstants,
    /// freesound.org, Creative Commons sounds.
    Freesound,
    /// A direct audio link or a video page clipped through yt-dlp.
    Link,
    /// A file put into the directory by hand; also any source this
    /// version does not know, so a newer index still loads.
    #[default]
    #[serde(other)]
    Local,
}

impl SourceKind {
    /// The name used in the index, the API and tool output.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Upload => "upload",
            Self::MyInstants => "myinstants",
            Self::Freesound => "freesound",
            Self::Link => "link",
        }
    }
}

/// A sound in the index.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SoundEntry {
    /// Stable identifier, also the file's stem when Sintra stored it.
    pub id: String,
    /// The name it is played by.
    pub name: String,
    /// Other names, in any language: «бадум-тсс» for "ba dum tss".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub aliases: Vec<String>,
    /// Words to find it by, such as "drum" or "fail".
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
    /// File name inside the soundpad directory.
    pub file: String,
    /// Where it came from.
    #[serde(default)]
    pub source: SourceKind,
    /// The page or file it was downloaded from.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    /// Its licence, as the source states it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licence: Option<String>,
    /// Who made it, for the attribution a licence asks for.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribution: Option<String>,
    /// How long it plays after the length cap, in milliseconds; 0 until
    /// first decoded.
    #[serde(default)]
    pub duration_ms: u32,
    /// Measured loudness before normalization, in dBFS; `None` until first
    /// decoded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loudness_db: Option<f32>,
    /// Whether the file is longer than the cap and is cut when played.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub trimmed: bool,
    /// When it was added, RFC 3339.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub added: Option<String>,
}

impl SoundEntry {
    /// The name and every alias.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        std::iter::once(self.name.as_str()).chain(self.aliases.iter().map(String::as_str))
    }
}

/// What is known about a sound before it is stored.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct NewSound {
    /// The name it is played by.
    pub name: String,
    /// Other names.
    pub aliases: Vec<String>,
    /// Search words.
    pub tags: Vec<String>,
    /// Where it came from.
    pub source: SourceKind,
    /// The page or file it was downloaded from.
    pub url: Option<String>,
    /// Its licence.
    pub licence: Option<String>,
    /// Its author.
    pub attribution: Option<String>,
}

/// An edit of a stored sound; `None` keeps the field.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct SoundChange {
    /// A new name.
    #[serde(default)]
    pub name: Option<String>,
    /// New aliases, replacing the old ones.
    #[serde(default)]
    pub aliases: Option<Vec<String>>,
    /// New tags, replacing the old ones.
    #[serde(default)]
    pub tags: Option<Vec<String>>,
}

/// Longest name or alias, in characters: names are spoken and typed.
pub const MAX_NAME: usize = 60;
/// Most aliases or tags on one sound.
pub const MAX_WORDS: usize = 12;

/// `text` trimmed, or an error when it is empty or too long.
pub fn checked_name(text: &str) -> Result<String, String> {
    let text = text.trim();
    if text.is_empty() || text.chars().count() > MAX_NAME {
        return Err(format!("a sound name must be 1 to {MAX_NAME} characters"));
    }
    Ok(text.to_owned())
}

/// The non-empty, distinct `words`, each checked like a name, at most
/// [`MAX_WORDS`].
pub fn checked_words(words: &[String]) -> Result<Vec<String>, String> {
    let mut out: Vec<String> = Vec::new();
    for word in words.iter().filter(|w| !w.trim().is_empty()) {
        let word = checked_name(word)?;
        if !out.contains(&word) {
            out.push(word);
        }
    }
    if out.len() > MAX_WORDS {
        return Err(format!("at most {MAX_WORDS} aliases or tags per sound"));
    }
    Ok(out)
}
