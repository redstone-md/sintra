//! English fast commands.

use super::Lexicon;
use sintra_media::SourceKind;

pub(super) static LEXICON: Lexicon = Lexicon {
    polite: &["please", "can", "could", "you"],
    play: &["play", "put on", "start playing", "turn on"],
    sources: &[
        ("on the radio", SourceKind::Radio),
        ("on radio", SourceKind::Radio),
        ("the radio", SourceKind::Radio),
        ("radio", SourceKind::Radio),
        ("from spotify", SourceKind::Spotify),
        ("on spotify", SourceKind::Spotify),
        ("from soundcloud", SourceKind::SoundCloud),
        ("on soundcloud", SourceKind::SoundCloud),
        ("from youtube", SourceKind::YouTube),
        ("on youtube", SourceKind::YouTube),
        ("from my library", SourceKind::Local),
    ],
    pause: &["pause", "pause the music", "hold on"],
    resume: &["resume", "continue", "unpause", "keep playing"],
    stop: &[
        "stop",
        "stop the music",
        "stop playing",
        "turn off the music",
        "enough",
    ],
    skip: &[
        "skip",
        "next",
        "next song",
        "next track",
        "skip this",
        "skip this song",
    ],
    now_playing: &[
        "what's playing",
        "what is playing",
        "what song is this",
        "what's this song",
    ],
    mute: &["mute", "mute it"],
    unmute: &["unmute", "unmute it"],
    louder: &["louder", "up", "increase", "raise"],
    quieter: &["quieter", "softer", "down", "lower", "decrease"],
    small: &["bit", "little", "slightly", "tad"],
    big: &["much", "lot", "way"],
    level: &["volume", "level"],
};
