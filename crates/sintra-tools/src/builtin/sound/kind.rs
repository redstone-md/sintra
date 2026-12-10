//! The four soundpad tools: their names, descriptions and argument schemas.

use serde_json::{Value, json};

/// Which soundpad tool.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Play,
    List,
    Search,
    Fetch,
}

impl Kind {
    pub(super) const ALL: [Self; 4] = [Self::Play, Self::List, Self::Search, Self::Fetch];

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Play => "sound.play",
            Self::List => "sound.list",
            Self::Search => "sound.search",
            Self::Fetch => "sound.fetch",
        }
    }

    pub(super) fn description(self) -> &'static str {
        match self {
            Self::Play => {
                "Play a soundpad sound (a meme sound, a jingle) in the caller's Discord voice channel. The name is matched loosely, in Russian or English. With over=true (default) it plays at once over speech and music; with over=false it waits until Sintra stops speaking. Inside a spoken reply the [звук:NAME] tag does the same."
            }
            Self::List => "List the soundpad: every sound's name, aliases and tags.",
            Self::Search => {
                "Search sounds by name or mood: the local soundpad and, unless internet=false, MyInstants and Freesound. Internet results are not stored; pass one's audio_url to sound.fetch to add it."
            }
            Self::Fetch => {
                "Download a sound from the internet into the soundpad: the best match of a query, a MyInstants or other sound page, a direct audio link, or a clip of a video link starting at start_seconds. Then it can be played with sound.play."
            }
        }
    }

    pub(super) fn parameters(self) -> Value {
        match self {
            Self::Play => json!({
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "The sound's name, as the user said it" },
                    "over": { "type": "boolean", "description": "Play over speech and music at once (default true)" }
                },
                "required": ["name"],
                "additionalProperties": false
            }),
            Self::List => {
                json!({ "type": "object", "properties": {}, "additionalProperties": false })
            }
            Self::Search => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "What the sound is, e.g. \"sad trombone\" or \"бадум-тсс\"" },
                    "internet": { "type": "boolean", "description": "Also search the internet (default true)" }
                },
                "required": ["query"],
                "additionalProperties": false
            }),
            Self::Fetch => json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Search the internet and take the best match" },
                    "url": { "type": "string", "description": "A sound page, an audio file or a video link" },
                    "name": { "type": "string", "description": "Name to store it under; the source's title when omitted" },
                    "aliases": { "type": "array", "items": { "type": "string" }, "description": "Other names, e.g. the Russian one" },
                    "start_seconds": { "type": "integer", "minimum": 0, "description": "Where a clip of a video starts" }
                },
                "additionalProperties": false
            }),
        }
    }
}
