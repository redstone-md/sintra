//! Freesound, a library of Creative Commons sounds with an API that needs a
//! free key (`FREESOUND_API_KEY`). Searches use the API; downloads use the
//! sounds' MP3 previews, which need no OAuth.

use super::{PAGE_BYTES, SEARCH_TIMEOUT};
use crate::application::ports::{Download, Downloader, KeySource, SoundSource};
use crate::domain::candidate::Candidate;
use crate::domain::entry::SourceKind;
use async_trait::async_trait;
use serde::Deserialize;
use sintra_shared::DomainError;
use std::sync::Arc;
use url::Url;

/// Name of the key in the environment or the secrets file.
pub const KEY: &str = "FREESOUND_API_KEY";
const SEARCH: &str = "https://freesound.org/apiv2/search/";
/// Longest sound asked for, in seconds: soundpad sounds are short.
const MAX_SECONDS: u32 = 15;

#[derive(Debug, Deserialize)]
struct Page {
    #[serde(default)]
    results: Vec<Sound>,
}

#[derive(Debug, Deserialize)]
struct Sound {
    name: String,
    #[serde(default)]
    username: Option<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    duration: Option<f64>,
    #[serde(default)]
    url: Option<String>,
    previews: Previews,
}

#[derive(Debug, Deserialize)]
struct Previews {
    #[serde(rename = "preview-hq-mp3")]
    hq_mp3: String,
}

/// Searches freesound.org with the configured key.
pub struct Freesound {
    http: Arc<dyn Downloader>,
    keys: KeySource,
}

impl Freesound {
    /// Reads the API through `http`, with the key from `keys`.
    pub fn new(http: Arc<dyn Downloader>, keys: KeySource) -> Self {
        Self { http, keys }
    }
}

#[async_trait]
impl SoundSource for Freesound {
    fn kind(&self) -> SourceKind {
        SourceKind::Freesound
    }

    async fn search(&self, query: &str, limit: usize) -> Result<Vec<Candidate>, DomainError> {
        let Some(key) = (self.keys)(KEY).filter(|k| !k.trim().is_empty()) else {
            return Ok(Vec::new());
        };
        let mut url = Url::parse(SEARCH).map_err(|e| DomainError::invalid(e.to_string()))?;
        url.query_pairs_mut()
            .append_pair("query", query)
            .append_pair("fields", "name,username,license,duration,url,previews")
            .append_pair("filter", &format!("duration:[0 TO {MAX_SECONDS}]"))
            .append_pair("page_size", &limit.clamp(1, 30).to_string());
        let answer = self
            .http
            .get(Download {
                url,
                headers: vec![("Authorization".into(), format!("Token {}", key.trim()))],
                max_bytes: PAGE_BYTES,
                timeout: SEARCH_TIMEOUT,
            })
            .await?;
        let page: Page = serde_json::from_slice(&answer.body)
            .map_err(|e| DomainError::unavailable(format!("unexpected Freesound answer: {e}")))?;
        Ok(page.results.into_iter().filter_map(candidate).collect())
    }

    async fn page(&self, _url: &Url) -> Option<Result<Candidate, DomainError>> {
        // Sound pages need OAuth to download the original; their previews
        // come through search, so a page link is treated as any other link.
        None
    }
}

fn candidate(sound: Sound) -> Option<Candidate> {
    let audio = Url::parse(&sound.previews.hq_mp3).ok()?;
    (audio.scheme() == "https").then_some(())?;
    Some(Candidate {
        source: SourceKind::Freesound,
        title: sound.name,
        audio_url: audio.to_string(),
        page_url: sound.url,
        licence: sound.license,
        attribution: sound.username,
        duration_ms: sound.duration.map(|s| (s * 1000.0) as u32),
    })
}

#[cfg(test)]
mod tests {
    use super::{Freesound, KEY};
    use crate::application::ports::{Download, Downloaded, Downloader, SoundSource};
    use async_trait::async_trait;
    use sintra_shared::DomainError;
    use std::sync::{Arc, Mutex};

    /// Answers every request with a canned search result and remembers it.
    #[derive(Default)]
    struct Canned(Mutex<Vec<Download>>);

    #[async_trait]
    impl Downloader for Canned {
        async fn get(&self, request: Download) -> Result<Downloaded, DomainError> {
            self.0.lock().unwrap().push(request.clone());
            let body = br#"{"count":1,"results":[{"name":"Rimshot","username":"someone",
                "license":"http://creativecommons.org/publicdomain/zero/1.0/","duration":1.4,
                "url":"https://freesound.org/people/someone/sounds/1/",
                "previews":{"preview-hq-mp3":"https://cdn.freesound.org/previews/0/1-hq.mp3"}}]}"#;
            Ok(Downloaded {
                url: request.url,
                content_type: Some("application/json".into()),
                body: body.to_vec(),
                cut: false,
            })
        }
    }

    /// Without a key nothing is asked; with one, the key goes in the
    /// header and the preview, licence and author come back.
    #[tokio::test]
    async fn searches_need_a_key_and_carry_the_licence() {
        let http = Arc::new(Canned::default());
        let none = Freesound::new(http.clone(), Arc::new(|_: &str| None));
        assert!(none.search("rimshot", 5).await.unwrap().is_empty());
        assert!(http.0.lock().unwrap().is_empty());
        let keyed = Freesound::new(
            http.clone(),
            Arc::new(|name: &str| (name == KEY).then(|| "test-key".to_owned())),
        );
        let found = keyed.search("rimshot", 5).await.unwrap();
        assert_eq!(found[0].attribution.as_deref(), Some("someone"));
        assert_eq!(found[0].duration_ms, Some(1400));
        assert!(found[0].licence.as_deref().unwrap().contains("zero"));
        let sent = &http.0.lock().unwrap()[0];
        assert_eq!(sent.headers[0].1, "Token test-key");
        assert!(sent.url.as_str().contains("query=rimshot"));
    }
}
