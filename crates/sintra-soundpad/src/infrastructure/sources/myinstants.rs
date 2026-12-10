//! MyInstants, a large soundboard of meme sounds uploaded by its users. It
//! has no API: the search page and each sound's page are read as HTML.
//! Pages are untrusted and change without notice, so parsing is fail-soft:
//! anything unexpected is skipped, never followed.

use super::{PAGE_BYTES, SEARCH_TIMEOUT};
use crate::application::ports::{Download, Downloader, SoundSource};
use crate::domain::candidate::Candidate;
use crate::domain::entry::SourceKind;
use async_trait::async_trait;
use dom_query::Document;
use sintra_shared::DomainError;
use std::sync::Arc;
use url::Url;

const BASE: &str = "https://www.myinstants.com";
/// Where the site keeps its sound files; links elsewhere are ignored.
const MEDIA: &str = "/media/sounds/";
/// What the site says about rights: uploads by its users, owners unknown.
const LICENCE: &str = "unknown: uploaded by a myinstants.com user";

/// Searches and reads myinstants.com.
pub struct MyInstants {
    http: Arc<dyn Downloader>,
}

impl MyInstants {
    /// Reads the site through `http`.
    pub fn new(http: Arc<dyn Downloader>) -> Self {
        Self { http }
    }

    async fn html(&self, url: Url) -> Result<String, DomainError> {
        let page = self
            .http
            .get(Download {
                url,
                headers: Vec::new(),
                max_bytes: PAGE_BYTES,
                timeout: SEARCH_TIMEOUT,
            })
            .await?;
        Ok(String::from_utf8_lossy(&page.body).into_owned())
    }
}

#[async_trait]
impl SoundSource for MyInstants {
    fn kind(&self) -> SourceKind {
        SourceKind::MyInstants
    }

    async fn search(&self, query: &str, limit: usize) -> Result<Vec<Candidate>, DomainError> {
        let mut url = Url::parse(BASE).map_err(|e| DomainError::invalid(e.to_string()))?;
        url.set_path("/en/search/");
        url.query_pairs_mut().append_pair("name", query);
        let html = self.html(url).await?;
        Ok(search_results(&html).into_iter().take(limit).collect())
    }

    async fn page(&self, url: &Url) -> Option<Result<Candidate, DomainError>> {
        let host = url.host_str()?;
        let ours = host == "myinstants.com" || host.ends_with(".myinstants.com");
        if !ours || !url.path().contains("/instant/") {
            return None;
        }
        Some(self.html(url.clone()).await.and_then(|html| {
            instant_page(&html, url)
                .ok_or_else(|| DomainError::invalid("no sound found on that MyInstants page"))
        }))
    }
}

/// The sounds of a search page: each `div.instant` with a play button that
/// names a file under [`MEDIA`] and a link with the sound's title.
pub fn search_results(html: &str) -> Vec<Candidate> {
    let document = Document::from(html);
    document
        .select("div.instant")
        .iter()
        .filter_map(|instant| {
            let onclick = instant.select("button.small-button").attr("onclick")?;
            let link = instant.select("a.instant-link");
            let title = link.text().trim().to_owned();
            let page = link
                .attr("href")
                .and_then(|href| absolute(&href))
                .map(String::from);
            Some(candidate(title, played_file(&onclick)?, page))
        })
        .collect()
}

/// The sound of one sound's page, from its `og:audio` and `og:title`.
pub fn instant_page(html: &str, url: &Url) -> Option<Candidate> {
    let document = Document::from(html);
    let meta = |property: &str| {
        document
            .select(&format!("meta[property=\"{property}\"]"))
            .attr("content")
            .map(|v| v.trim().to_owned())
    };
    let audio = absolute(&meta("og:audio")?).filter(|u| u.path().starts_with(MEDIA))?;
    let title = meta("og:title").unwrap_or_default();
    let title = title
        .trim_end_matches(" - Sound Button")
        .trim_end_matches(" - Instant Sound Button")
        .to_owned();
    Some(candidate(title, audio, Some(url.to_string())))
}

/// The file in `play('/media/sounds/x.mp3', ...)`.
fn played_file(onclick: &str) -> Option<Url> {
    let start = onclick.find("play('")? + "play('".len();
    let path = &onclick[start..];
    let path = &path[..path.find('\'')?];
    absolute(path).filter(|u| u.path().starts_with(MEDIA))
}

/// `href` on the site, refusing links that leave it.
fn absolute(href: &str) -> Option<Url> {
    let base = Url::parse(BASE).ok()?;
    let url = base.join(href).ok()?;
    (url.host_str() == base.host_str() && url.scheme() == "https").then_some(url)
}

fn candidate(title: String, audio: Url, page: Option<String>) -> Candidate {
    let title = if title.is_empty() {
        audio
            .path()
            .rsplit('/')
            .next()
            .unwrap_or("sound")
            .to_owned()
    } else {
        title
    };
    Candidate {
        source: SourceKind::MyInstants,
        title,
        audio_url: audio.to_string(),
        page_url: page,
        licence: Some(LICENCE.to_owned()),
        attribution: Some("myinstants.com".to_owned()),
        duration_ms: None,
    }
}

#[cfg(test)]
mod tests {
    use super::{instant_page, search_results};
    use url::Url;

    /// Results are read from the search page's markup; buttons pointing
    /// off the site or outside its media folder are dropped.
    #[test]
    fn search_and_instant_pages_are_parsed() {
        let html = include_str!("../fixtures/myinstants_search.html");
        let found = search_results(html);
        let titles: Vec<&str> = found.iter().map(|c| c.title.as_str()).collect();
        assert_eq!(titles, ["BRUH", "Sad Trombone"]);
        assert_eq!(
            found[0].audio_url,
            "https://www.myinstants.com/media/sounds/movie_1.mp3"
        );
        assert_eq!(
            found[1].page_url.as_deref(),
            Some("https://www.myinstants.com/en/instant/sad-trombone/")
        );
        let page = Url::parse("https://www.myinstants.com/en/instant/bruh/").unwrap();
        let html = include_str!("../fixtures/myinstants_instant.html");
        let sound = instant_page(html, &page).unwrap();
        assert_eq!(sound.title, "BRUH");
        assert!(sound.audio_url.ends_with("/media/sounds/movie_1.mp3"));
    }
}
