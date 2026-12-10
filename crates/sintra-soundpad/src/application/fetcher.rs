//! Filling the soundpad from the internet: searching the sources and
//! downloading a found sound, a sound page, an audio link or a clip of a
//! video, then storing it with its source and licence.

use crate::application::library::{Soundpad, ext_of};
use crate::application::ports::{Clipper, Download, Downloader, SoundSource};
use crate::domain::candidate::Candidate;
use crate::domain::entry::{NewSound, SoundEntry, SourceKind};
use sintra_shared::DomainError;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

/// Size and time limits of a download.
#[derive(Debug, Clone, Copy)]
pub struct FetchLimits {
    /// Largest audio file accepted, in bytes.
    pub max_bytes: usize,
    /// Time limit of one download.
    pub timeout: Duration,
}

impl Default for FetchLimits {
    fn default() -> Self {
        Self {
            max_bytes: 5 * 1024 * 1024,
            timeout: Duration::from_secs(25),
        }
    }
}

/// What to fetch.
#[derive(Debug, Clone)]
pub enum Target {
    /// The best internet match of a search.
    Query(String),
    /// A sound page, an audio file or a video page.
    Url(String),
    /// A result of an earlier search.
    Candidate(Candidate),
}

/// A request to add a sound from the internet.
#[derive(Debug, Clone)]
pub struct FetchRequest {
    /// What to fetch.
    pub target: Target,
    /// The name to store it under; the source's title when unset.
    pub name: Option<String>,
    /// Other names.
    pub aliases: Vec<String>,
    /// Where a clip of a video starts.
    pub start: Duration,
}

impl FetchRequest {
    /// Fetches `target` under the source's title.
    pub fn new(target: Target) -> Self {
        Self {
            target,
            name: None,
            aliases: Vec::new(),
            start: Duration::ZERO,
        }
    }
}

/// Searches internet sources and adds what it downloads to a soundpad.
pub struct SoundFetcher {
    pad: Arc<Soundpad>,
    http: Arc<dyn Downloader>,
    sources: Vec<Arc<dyn SoundSource>>,
    clipper: Option<Arc<dyn Clipper>>,
    limits: FetchLimits,
}

impl SoundFetcher {
    /// A fetcher into `pad` that downloads through `http`.
    pub fn new(
        pad: Arc<Soundpad>,
        http: Arc<dyn Downloader>,
        sources: Vec<Arc<dyn SoundSource>>,
        limits: FetchLimits,
    ) -> Self {
        Self {
            pad,
            http,
            sources,
            clipper: None,
            limits,
        }
    }

    /// Clips video links with `clipper`; without one they are refused.
    pub fn with_clipper(mut self, clipper: Arc<dyn Clipper>) -> Self {
        self.clipper = Some(clipper);
        self
    }

    /// The soundpad it fills.
    pub fn soundpad(&self) -> &Arc<Soundpad> {
        &self.pad
    }

    /// Up to `limit` results from each source. A source that fails is
    /// logged and skipped, so one site being down hides only its results.
    pub async fn search(&self, query: &str, limit: usize) -> Vec<Candidate> {
        let mut found = Vec::new();
        for source in &self.sources {
            match source.search(query, limit).await {
                Ok(results) => found.extend(results),
                Err(error) => tracing::info!(
                    source = source.kind().as_str(),
                    error = %error.message(),
                    "sound search failed"
                ),
            }
        }
        found
    }

    /// Downloads and stores a sound.
    pub async fn fetch(&self, request: FetchRequest) -> Result<SoundEntry, DomainError> {
        let candidate = match &request.target {
            Target::Candidate(candidate) => candidate.clone(),
            Target::Query(query) => self
                .search(query, 1)
                .await
                .into_iter()
                .next()
                .ok_or_else(|| DomainError::invalid(format!("no sound found for {query:?}")))?,
            Target::Url(link) => return self.fetch_link(link, &request).await,
        };
        let url = parse(&candidate.audio_url)?;
        let (bytes, ext) = self.download_audio(&url).await?;
        let sound = describe(&candidate, &request);
        self.pad.add(&bytes, ext, sound).await
    }

    async fn fetch_link(
        &self,
        link: &str,
        request: &FetchRequest,
    ) -> Result<SoundEntry, DomainError> {
        let url = parse(link)?;
        for source in &self.sources {
            if let Some(found) = source.page(&url).await {
                let request = FetchRequest {
                    target: Target::Candidate(found?),
                    ..request.clone()
                };
                return Box::pin(self.fetch(request)).await;
            }
        }
        let page = self.get(&url).await?;
        let candidate = Candidate {
            source: SourceKind::Link,
            title: url
                .path_segments()
                .and_then(|mut s| s.next_back())
                .and_then(|last| last.rsplit_once('.').map(|(stem, _)| stem.to_owned()))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| url.host_str().unwrap_or("link").to_owned()),
            audio_url: url.to_string(),
            page_url: Some(url.to_string()),
            licence: None,
            attribution: url.host_str().map(str::to_owned),
            duration_ms: None,
        };
        let sound = describe(&candidate, request);
        if let Some(ext) = audio_ext(&page.url, page.content_type.as_deref()) {
            check_size(page.cut, self.limits.max_bytes)?;
            return self.pad.add(&page.body, ext, sound).await;
        }
        // A page, not a file: the host already passed the guard above.
        let clipper = self.clipper.as_ref().ok_or_else(|| {
            DomainError::invalid("that link is no audio file and video links are not enabled")
        })?;
        let clip = clipper
            .clip(&url, request.start, self.pad.max_length())
            .await?;
        self.pad.add(&clip, "wav", sound).await
    }

    /// The bytes and extension of an audio file at `url`.
    async fn download_audio(&self, url: &Url) -> Result<(Vec<u8>, &'static str), DomainError> {
        let file = self.get(url).await?;
        let ext = audio_ext(&file.url, file.content_type.as_deref())
            .ok_or_else(|| DomainError::invalid("the link is not an audio file"))?;
        check_size(file.cut, self.limits.max_bytes)?;
        Ok((file.body, ext))
    }

    async fn get(&self, url: &Url) -> Result<crate::application::ports::Downloaded, DomainError> {
        self.http
            .get(Download {
                url: url.clone(),
                headers: Vec::new(),
                max_bytes: self.limits.max_bytes,
                timeout: self.limits.timeout,
            })
            .await
    }
}

fn parse(link: &str) -> Result<Url, DomainError> {
    let url = Url::parse(link.trim()).map_err(|_| DomainError::invalid("not a link"))?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(DomainError::invalid(
            "only http and https links can be fetched",
        ));
    }
    Ok(url)
}

fn check_size(cut: bool, max_bytes: usize) -> Result<(), DomainError> {
    if cut {
        return Err(DomainError::invalid(format!(
            "the file is larger than {} MB",
            max_bytes / (1024 * 1024)
        )));
    }
    Ok(())
}

/// The extension an audio answer is stored with: from its MIME type, else
/// from the file name when the server says only "binary". `None` for
/// anything that is no audio, such as a web page.
fn audio_ext(url: &Url, content_type: Option<&str>) -> Option<&'static str> {
    let mime = content_type
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let by_name = || ext_of(url.path());
    match mime.as_str() {
        "audio/mpeg" | "audio/mp3" => Some("mp3"),
        "audio/ogg" | "application/ogg" | "audio/opus" => Some("ogg"),
        "audio/wav" | "audio/x-wav" | "audio/wave" | "audio/vnd.wave" => Some("wav"),
        "audio/flac" | "audio/x-flac" => Some("flac"),
        "audio/mp4" | "audio/x-m4a" | "audio/aac" => Some("m4a"),
        "" | "application/octet-stream" | "binary/octet-stream" => by_name(),
        other if other.starts_with("audio/") => by_name(),
        _ => None,
    }
}

/// What to store about a sound from `candidate`, named as `request` asks.
fn describe(candidate: &Candidate, request: &FetchRequest) -> NewSound {
    let title: String = candidate.title.chars().take(60).collect();
    NewSound {
        name: request.name.clone().unwrap_or(title),
        aliases: request.aliases.clone(),
        tags: Vec::new(),
        source: candidate.source,
        url: candidate
            .page_url
            .clone()
            .or(Some(candidate.audio_url.clone())),
        licence: candidate.licence.clone(),
        attribution: candidate.attribution.clone(),
    }
}

#[cfg(test)]
#[path = "fetcher_tests.rs"]
mod tests;
