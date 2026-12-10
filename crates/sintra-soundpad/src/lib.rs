//! Soundpad: Sintra's own library of short sounds, from meme clips to
//! jingles, that it plays in voice rooms between or over its words.
//!
//! Sounds are ordinary audio files (MP3, Ogg, Opus, WAV) in one directory
//! with an index of names in Russian and English, tags, where each came from
//! and under which licence. [`Soundpad`] resolves a spoken or typed name to a
//! sound, typo-tolerant and across scripts, and decodes it with ffmpeg into
//! [`Pcm`] matched to the loudness of speech and capped in length.
//! [`SoundFetcher`] fills the library from internet sources: MyInstants,
//! Freesound and direct or video links, always through the guarded
//! [`Downloader`] the caller provides.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::fetcher::{FetchLimits, FetchRequest, SoundFetcher, Target};
pub use application::library::{Soundpad, SoundpadSettings};
pub use application::ports::{
    Clipper, Decoder, Download, Downloaded, Downloader, KeySource, SoundSource,
};
pub use application::seed::{STARTER, SeedReport};
pub use domain::audio::{Pcm, RATE};
pub use domain::candidate::Candidate;
pub use domain::entry::{NewSound, SoundChange, SoundEntry, SourceKind};
pub use infrastructure::ffmpeg::Ffmpeg;
pub use infrastructure::sources::{Freesound, MyInstants, YtDlpClipper};
