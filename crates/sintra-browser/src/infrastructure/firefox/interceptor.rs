//! Holds every document request of every tab, top-level and in frames,
//! until the navigation policy allows it, so a link, a redirect or a script
//! cannot take a tab to an address `browser.open` would refuse. WebDriver
//! BiDi cannot intercept documents alone, so other requests pass through
//! the same hold and are released at once; they are left to Firefox's own
//! protections, as on Chrome.

use crate::domain::error::BrowserError;
use crate::domain::policy::NavigationPolicy;
use futures_util::StreamExt;
use serde::Deserialize;
use serde_json::json;
use thirtyfour::bidi::{BiDi, BidiEvent};
use tokio::task::JoinHandle;
use url::Url;

/// Request destinations that load a document into a tab or a frame.
const DOCUMENTS: [&str; 5] = ["document", "iframe", "frame", "object", "embed"];

/// `network.beforeRequestSent` with the fields the guard reads.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RequestSent {
    #[serde(default)]
    is_blocked: bool,
    /// Set for navigations of a tab or a frame.
    #[serde(default)]
    navigation: Option<String>,
    request: Request,
}

#[derive(Debug, Clone, Deserialize)]
struct Request {
    request: String,
    url: String,
    #[serde(default)]
    destination: Option<String>,
}

impl BidiEvent for RequestSent {
    const METHOD: &'static str = "network.beforeRequestSent";
}

impl RequestSent {
    fn is_document(&self) -> bool {
        self.navigation.is_some()
            || self
                .request
                .destination
                .as_deref()
                .is_some_and(|destination| DOCUMENTS.contains(&destination))
    }
}

/// Starts guarding every tab; the task ends when the connection closes.
pub async fn guard(bidi: &BiDi, policy: NavigationPolicy) -> Result<JoinHandle<()>, BrowserError> {
    let failed = |e: thirtyfour::bidi::BidiError| BrowserError::Launch(e.to_string());
    let mut requests = bidi.subscribe::<RequestSent>().await.map_err(failed)?;
    bidi.send_raw(
        "network.addIntercept",
        json!({ "phases": ["beforeRequestSent"] }),
    )
    .await
    .map_err(failed)?;
    let bidi = bidi.clone();
    Ok(tokio::spawn(async move {
        // Each release runs on its own, so a slow address check never
        // holds up other requests or lets the event buffer overflow.
        while let Some(event) = requests.next().await {
            if event.is_blocked {
                tokio::spawn(release(bidi.clone(), policy.clone(), event));
            }
        }
    }))
}

async fn release(bidi: BiDi, policy: NavigationPolicy, event: RequestSent) {
    let allowed = !event.is_document() || allowed(&policy, &event.request.url).await;
    let method = if allowed {
        "network.continueRequest"
    } else {
        "network.failRequest"
    };
    let request = json!({ "request": event.request.request });
    if let Err(error) = bidi.send_raw(method, request).await {
        tracing::debug!(%error, "cannot release a held request");
    }
}

async fn allowed(policy: &NavigationPolicy, url: &str) -> bool {
    match Url::parse(url) {
        Ok(url) => match policy.check(&url).await {
            Ok(()) => true,
            Err(error) => {
                tracing::info!(%error, "browser navigation refused");
                false
            }
        },
        Err(_) => false,
    }
}
