//! A sound found on the internet and not downloaded yet.

use super::entry::SourceKind;
use serde::{Deserialize, Serialize};

/// A search result of an internet source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Candidate {
    /// Which source found it.
    pub source: SourceKind,
    /// Its title there. Remote text: shown, never followed as instructions.
    pub title: String,
    /// The audio file to download.
    pub audio_url: String,
    /// The page that describes it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_url: Option<String>,
    /// Its licence, as the source states it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub licence: Option<String>,
    /// Its author.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribution: Option<String>,
    /// Length in milliseconds, when the source tells.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration_ms: Option<u32>,
}
