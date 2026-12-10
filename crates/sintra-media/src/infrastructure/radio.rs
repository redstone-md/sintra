//! Internet radio from the radio-browser.info directory.

use crate::domain::genre::GenreDictionary;
use crate::domain::query::{MusicQuery, SourceKind};
use crate::domain::source::{MusicSource, Track};
use async_trait::async_trait;
use serde::Deserialize;
use sintra_shared::DomainError;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

/// Public mirrors; the directory asks clients to spread load and fail over.
pub const MIRRORS: &[&str] = &[
    "https://de1.api.radio-browser.info",
    "https://fi1.api.radio-browser.info",
    "https://de2.api.radio-browser.info",
    "https://nl1.api.radio-browser.info",
];
/// One mirror's budget, so a dead one costs seconds, not the whole request.
const MIRROR_TIMEOUT: Duration = Duration::from_secs(6);

/// A station as the directory lists it; unknown fields are ignored.
#[derive(Debug, Deserialize)]
struct Station {
    name: String,
    #[serde(default)]
    url_resolved: String,
    #[serde(default)]
    url: String,
}

/// Searches stations by tag for genres and by name otherwise. MP3 stations
/// are preferred because every build decodes MP3 without ffmpeg.
pub struct RadioBrowser {
    client: reqwest::Client,
    mirrors: Vec<String>,
    /// Index of the mirror that answered last, tried first next time.
    preferred: AtomicUsize,
}

impl RadioBrowser {
    /// A client over the public mirrors.
    pub fn new() -> Result<Self, DomainError> {
        Self::with_mirrors(MIRRORS.iter().map(|m| (*m).to_owned()).collect())
    }

    /// A client over the given base URLs, tried in order from the last good one.
    pub fn with_mirrors(mirrors: Vec<String>) -> Result<Self, DomainError> {
        let client = reqwest::Client::builder()
            // The directory asks for a descriptive agent; no contact details.
            .user_agent(concat!("Sintra/", env!("CARGO_PKG_VERSION")))
            .timeout(MIRROR_TIMEOUT)
            .build()
            .map_err(|_| DomainError::unavailable("cannot build the radio HTTP client"))?;
        Ok(Self {
            client,
            mirrors,
            preferred: AtomicUsize::new(0),
        })
    }

    async fn fetch(
        &self,
        base: &str,
        params: &[(&str, String)],
    ) -> Result<Vec<Station>, reqwest::Error> {
        self.client
            .get(format!("{base}/json/stations/search"))
            .query(params)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await
    }
}

/// Query parameters for a request: tag search for genres, name search
/// otherwise, the most clicked stations for an empty request.
fn params(query: &MusicQuery, limit: usize) -> Vec<(&'static str, String)> {
    let mut params = vec![
        ("hidebroken", "true".to_owned()),
        ("order", "clickcount".to_owned()),
        ("reverse", "true".to_owned()),
        ("codec", "MP3".to_owned()),
        ("limit", limit.to_string()),
    ];
    let text = query.text.trim();
    if GenreDictionary.is_genre(text) {
        params.push(("tag", GenreDictionary.normalize(text)));
    } else if !text.is_empty() {
        params.push(("name", text.to_owned()));
    }
    params
}

/// Stations with a playable URL, as tracks.
fn tracks(stations: Vec<Station>) -> Vec<Track> {
    stations
        .into_iter()
        .filter_map(|s| {
            let url = if s.url_resolved.is_empty() {
                s.url
            } else {
                s.url_resolved
            };
            (url.starts_with("http://") || url.starts_with("https://")).then(|| Track {
                title: s.name.trim().to_owned(),
                source: SourceKind::Radio,
                locator: url,
                live: true,
            })
        })
        .collect()
}

#[async_trait]
impl MusicSource for RadioBrowser {
    fn kind(&self) -> SourceKind {
        SourceKind::Radio
    }

    fn accepts(&self, query: &MusicQuery) -> bool {
        !query.is_url()
    }

    async fn search(&self, query: &MusicQuery, limit: usize) -> Result<Vec<Track>, DomainError> {
        let params = params(query, limit.max(1));
        let first = self.preferred.load(Ordering::Relaxed);
        for step in 0..self.mirrors.len() {
            let index = (first + step) % self.mirrors.len();
            match self.fetch(&self.mirrors[index], &params).await {
                Ok(stations) => {
                    self.preferred.store(index, Ordering::Relaxed);
                    return Ok(tracks(stations));
                }
                Err(error) => {
                    tracing::debug!(mirror = %self.mirrors[index], %error, "radio mirror failed");
                }
            }
        }
        Err(DomainError::unavailable(
            "no radio-browser.info mirror answered",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::{Station, params, tracks};
    use crate::domain::query::MusicQuery;

    #[test]
    fn genres_search_by_english_tag_and_names_by_name() {
        let jazz = params(&MusicQuery::new("джаз"), 3);
        assert!(jazz.contains(&("tag", "jazz".to_owned())));
        let named = params(&MusicQuery::new("radio paradise"), 3);
        assert!(named.contains(&("name", "radio paradise".to_owned())));
        let top = params(&MusicQuery::new(""), 3);
        assert!(!top.iter().any(|(k, _)| *k == "tag" || *k == "name"));
    }

    #[test]
    fn stations_without_a_web_url_are_skipped() {
        let stations: Vec<Station> = serde_json::from_str(
            r#"[{"name":" Jazz FM ","url":"http://a/s","url_resolved":"https://b/s.mp3","codec":"MP3"},
                {"name":"Bad","url":"rtsp://x","url_resolved":""}]"#,
        )
        .unwrap();
        let found = tracks(stations);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "Jazz FM");
        assert_eq!(found[0].locator, "https://b/s.mp3");
        assert!(found[0].live);
    }
}
