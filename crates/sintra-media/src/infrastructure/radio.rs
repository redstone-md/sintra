//! Internet radio from the radio-browser.info directory.

use crate::domain::genre::GenreDictionary;
use crate::domain::query::{MusicQuery, SourceKind};
use crate::domain::request::RequestKind;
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

/// Stations fetched per wanted result, so ranking has a choice.
const OVERFETCH: usize = 5;

/// A station as the directory lists it; unknown fields are ignored.
#[derive(Debug, Deserialize)]
struct Station {
    name: String,
    #[serde(default)]
    url_resolved: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    votes: u32,
    #[serde(default)]
    clickcount: u32,
    #[serde(default)]
    bitrate: u32,
    /// 1 when the directory's last check of the stream succeeded.
    #[serde(default = "checked_ok")]
    lastcheckok: u8,
}

fn checked_ok() -> u8 {
    1
}

impl Station {
    /// Rank among stations of a search: a stream that answered the last
    /// check first, then a usual bitrate (64 to 320 kbit/s; 0 is unknown),
    /// then votes and clicks on a log scale, so one huge station does not
    /// hide every other.
    fn rank(&self) -> f64 {
        let alive = if self.lastcheckok == 1 { 100.0 } else { 0.0 };
        let bitrate = match self.bitrate {
            64..=320 => 10.0,
            0 => 3.0,
            _ => 0.0,
        };
        let popularity = f64::from(self.votes).ln_1p() + 0.5 * f64::from(self.clickcount).ln_1p();
        alive + bitrate + popularity
    }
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
        ("order", "votes".to_owned()),
        ("reverse", "true".to_owned()),
        ("codec", "MP3".to_owned()),
        ("limit", (limit * OVERFETCH).to_string()),
    ];
    let text = query.text.trim();
    match GenreDictionary.classify(text) {
        RequestKind::Station { tag } | RequestKind::Mix { genre: tag, .. } => {
            params.push(("tag", tag));
        }
        _ if !text.is_empty() => params.push(("name", text.to_owned())),
        _ => {}
    }
    params
}

/// The best `limit` stations with a playable URL, as tracks.
fn tracks(mut stations: Vec<Station>, limit: usize) -> Vec<Track> {
    stations.sort_by(|a, b| b.rank().total_cmp(&a.rank()));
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
        .take(limit)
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
        let limit = limit.max(1);
        let params = params(query, limit);
        let first = self.preferred.load(Ordering::Relaxed);
        for step in 0..self.mirrors.len() {
            let index = (first + step) % self.mirrors.len();
            match self.fetch(&self.mirrors[index], &params).await {
                Ok(stations) => {
                    self.preferred.store(index, Ordering::Relaxed);
                    return Ok(tracks(stations, limit));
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
    fn live_stations_with_a_usual_bitrate_and_votes_come_first() {
        let stations: Vec<Station> = serde_json::from_str(
            r#"[{"name":"Dead","url":"http://a","votes":9000,"bitrate":128,"lastcheckok":0},
                {"name":"Odd","url":"http://b","votes":500,"bitrate":0},
                {"name":"Good","url":"http://c","votes":400,"bitrate":128},
                {"name":"Quiet","url":"http://d","votes":2,"bitrate":192}]"#,
        )
        .unwrap();
        let names: Vec<String> = tracks(stations, 3).into_iter().map(|t| t.title).collect();
        assert_eq!(names, ["Good", "Quiet", "Odd"]);
    }

    #[test]
    fn stations_without_a_web_url_are_skipped() {
        let stations: Vec<Station> = serde_json::from_str(
            r#"[{"name":" Jazz FM ","url":"http://a/s","url_resolved":"https://b/s.mp3","codec":"MP3"},
                {"name":"Bad","url":"rtsp://x","url_resolved":""}]"#,
        )
        .unwrap();
        let found = tracks(stations, 3);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].title, "Jazz FM");
        assert_eq!(found[0].locator, "https://b/s.mp3");
        assert!(found[0].live);
    }
}
