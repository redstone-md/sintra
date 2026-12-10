//! Media domain: what the user asked to hear and where it comes from.
//!
//! Each source (internet radio, yt-dlp sites, Spotify, local files) implements
//! [`MusicSource`]; the [`SourceRouter`] picks the order for a [`MusicQuery`]
//! and the [`MusicCatalog`] asks them in turn. [`RadioBrowser`] and [`YtDlp`]
//! are the built-in sources.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::catalog::MusicCatalog;
pub use application::router::SourceRouter;
pub use domain::genre::GenreDictionary;
pub use domain::query::{MusicQuery, SourceKind};
pub use domain::source::{MusicSource, Track};
pub use infrastructure::{RadioBrowser, YtDlp};
