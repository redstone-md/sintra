//! Media domain: what the user asked to hear and where it comes from.
//!
//! Each source (internet radio, yt-dlp sites, Spotify, local files) implements
//! [`MusicSource`]; the [`SourceRouter`] picks one for a [`MusicQuery`].

pub mod application;
pub mod domain;

pub use application::router::SourceRouter;
pub use domain::genre::GenreDictionary;
pub use domain::query::{MusicQuery, SourceKind};
pub use domain::source::{MusicSource, Track};
