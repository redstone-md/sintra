//! Reads Spotify links through the public page and oEmbed, without an account.

use crate::domain::spotify::{SpotifyLink, SpotifyMeta, SpotifyReader};
use async_trait::async_trait;
use serde::Deserialize;
use sintra_shared::DomainError;
use std::time::Duration;

/// Spotify's oEmbed endpoint; it gives the title but not the artist.
const OEMBED: &str = "https://open.spotify.com/oembed";
/// One request's budget: the answer only names a search.
const TIMEOUT: Duration = Duration::from_secs(6);

/// The part of an oEmbed answer used.
#[derive(Debug, Deserialize)]
struct OEmbed {
    #[serde(default)]
    title: Option<String>,
}

/// The title of an oEmbed answer.
fn oembed_title(body: &str) -> Option<String> {
    serde_json::from_str::<OEmbed>(body).ok()?.title
}

/// Reads the `og:` metadata of a Spotify page ("Artist · Album · Song"),
/// and oEmbed when the page does not say.
pub struct SpotifyPages {
    client: reqwest::Client,
}

impl SpotifyPages {
    /// A reader with its own HTTP client.
    pub fn new() -> Result<Self, DomainError> {
        let client = reqwest::Client::builder()
            .user_agent(concat!("Sintra/", env!("CARGO_PKG_VERSION")))
            .timeout(TIMEOUT)
            .build()
            .map_err(|_| DomainError::unavailable("cannot build the Spotify HTTP client"))?;
        Ok(Self { client })
    }

    async fn page(&self, link: &SpotifyLink) -> Result<SpotifyMeta, reqwest::Error> {
        let html = self
            .client
            .get(link.page_url())
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        Ok(SpotifyMeta::from_page(&html))
    }

    async fn oembed(&self, link: &SpotifyLink) -> Result<SpotifyMeta, reqwest::Error> {
        let body = self
            .client
            .get(OEMBED)
            .query(&[("url", link.page_url())])
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;
        Ok(SpotifyMeta {
            title: oembed_title(&body),
            description: None,
        })
    }
}

#[async_trait]
impl SpotifyReader for SpotifyPages {
    async fn search_text(&self, link: &SpotifyLink) -> Result<String, DomainError> {
        match self.page(link).await {
            Ok(meta) => {
                if let Some(text) = meta.search_text(link.kind) {
                    return Ok(text);
                }
            }
            Err(error) => tracing::info!(%error, "Spotify page unavailable; trying oEmbed"),
        }
        let meta = self.oembed(link).await.map_err(|error| {
            tracing::info!(%error, "Spotify oEmbed failed");
            DomainError::invalid("Spotify does not know that link; check that it is complete")
        })?;
        meta.search_text(link.kind)
            .ok_or_else(|| DomainError::invalid("Spotify gave no title for that link"))
    }
}

#[cfg(test)]
mod tests {
    use super::oembed_title;

    #[test]
    fn the_oembed_title_is_read() {
        let body = r#"{"html":"<iframe></iframe>","provider_name":"Spotify","type":"rich","title":"Never Gonna Give You Up"}"#;
        assert_eq!(
            oembed_title(body).as_deref(),
            Some("Never Gonna Give You Up")
        );
        assert_eq!(oembed_title("not json"), None);
    }
}
