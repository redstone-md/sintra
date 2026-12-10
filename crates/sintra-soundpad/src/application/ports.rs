//! What the soundpad needs from outside: decoding audio, guarded HTTP,
//! clipping video links, keys and internet sources.

use crate::domain::audio::Pcm;
use crate::domain::candidate::Candidate;
use crate::domain::entry::SourceKind;
use async_trait::async_trait;
use sintra_shared::DomainError;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

/// Turns an audio file into [`Pcm`].
#[async_trait]
pub trait Decoder: Send + Sync {
    /// The first `limit` of the file at `path`, mono at [`crate::RATE`].
    /// Fails when the file is no audio it can read.
    async fn decode(&self, path: &Path, limit: Duration) -> Result<Pcm, DomainError>;
}

/// A GET through the caller's guarded client.
#[derive(Debug, Clone)]
pub struct Download {
    /// The address.
    pub url: Url,
    /// Extra headers; values may hold keys and are never logged.
    pub headers: Vec<(String, String)>,
    /// Most bytes read.
    pub max_bytes: usize,
    /// Time limit for the whole download.
    pub timeout: Duration,
}

/// The answer to a [`Download`].
#[derive(Debug, Clone)]
pub struct Downloaded {
    /// The address after redirects.
    pub url: Url,
    /// The `Content-Type`, if any.
    pub content_type: Option<String>,
    /// The body, at most `max_bytes`.
    pub body: Vec<u8>,
    /// Whether the body was longer than `max_bytes`.
    pub cut: bool,
}

/// HTTP that only reaches public addresses, with redirects checked at
/// every hop. The soundpad never opens connections of its own.
#[async_trait]
pub trait Downloader: Send + Sync {
    /// Sends the GET; any status but success is an error.
    async fn get(&self, request: Download) -> Result<Downloaded, DomainError>;
}

/// Cuts a piece of the audio of a video or podcast page.
#[async_trait]
pub trait Clipper: Send + Sync {
    /// `length` of audio from `start` of the page at `url`, as a WAV file.
    async fn clip(
        &self,
        url: &Url,
        start: Duration,
        length: Duration,
    ) -> Result<Vec<u8>, DomainError>;
}

/// Looks up a key by name, from the environment or the secrets file.
pub type KeySource = Arc<dyn Fn(&str) -> Option<String> + Send + Sync>;

/// An internet catalog of sounds.
#[async_trait]
pub trait SoundSource: Send + Sync {
    /// Which source this is.
    fn kind(&self) -> SourceKind;

    /// Up to `limit` sounds matching `query`. A source that needs a key it
    /// does not have answers with nothing.
    async fn search(&self, query: &str, limit: usize) -> Result<Vec<Candidate>, DomainError>;

    /// The sound a page of this source shows, for links to its pages;
    /// `None` when `url` is not one of them.
    async fn page(&self, url: &Url) -> Option<Result<Candidate, DomainError>>;
}
