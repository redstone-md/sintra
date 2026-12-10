//! The soundpad's downloads through the same guard as `web.fetch`: public
//! addresses only, every redirect checked, a byte cap and a time limit.

use super::fetcher::{Fetcher, Request};
use async_trait::async_trait;
use reqwest::Method;
use sintra_shared::DomainError;
use sintra_soundpad::{Download, Downloaded, Downloader};
use std::sync::Arc;

/// [`Downloader`] over the guarded fetch client.
struct GuardedDownloader {
    fetcher: Fetcher,
}

/// The guarded client as the soundpad's [`Downloader`].
pub fn guarded_downloader() -> Result<Arc<dyn Downloader>, DomainError> {
    Ok(Arc::new(GuardedDownloader {
        fetcher: Fetcher::new()?,
    }))
}

#[async_trait]
impl Downloader for GuardedDownloader {
    async fn get(&self, download: Download) -> Result<Downloaded, DomainError> {
        let request = Request {
            method: Method::GET,
            url: download.url,
            headers: download.headers,
            body: None,
        };
        let raw = tokio::time::timeout(
            download.timeout,
            self.fetcher
                .follow_raw(request, download.max_bytes, |_| Ok(())),
        )
        .await
        .map_err(|_| DomainError::unavailable("the download took too long"))??;
        if !(200..300).contains(&raw.status) {
            return Err(DomainError::unavailable(format!(
                "the server answered with HTTP status {}",
                raw.status
            )));
        }
        Ok(Downloaded {
            url: raw.url,
            content_type: raw.content_type,
            body: raw.body,
            cut: raw.cut,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::guarded_downloader;
    use sintra_shared::ErrorKind;
    use sintra_soundpad::Download;
    use std::time::Duration;
    use url::Url;

    /// A sound link cannot reach the home network or the cloud metadata
    /// endpoint, however it is written.
    #[tokio::test]
    async fn private_addresses_are_refused() {
        // reqwest is built without a crypto provider; the binary installs ring.
        #[allow(deprecated)]
        let _ = rustls::crypto::ring::default_provider().install_default();
        let http = guarded_downloader().unwrap();
        for link in [
            "http://169.254.169.254/latest/meta-data",
            "http://127.0.0.1:7400/api/v1/sounds",
            "http://router.lan/a.mp3",
        ] {
            let refused = http
                .get(Download {
                    url: Url::parse(link).unwrap(),
                    headers: Vec::new(),
                    max_bytes: 1024,
                    timeout: Duration::from_secs(2),
                })
                .await
                .unwrap_err();
            assert_eq!(refused.kind(), ErrorKind::Invalid, "{link}");
        }
    }
}
