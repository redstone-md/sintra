//! Holds every document request of a tab, top-level and in frames, until
//! the navigation policy allows it, so a link, a redirect or a script
//! cannot take the tab to an address `browser.open` would refuse.
//! Subresources (images, scripts, XHR) are left to Chrome's own private
//! network protections: checking each would slow every page.

use crate::domain::error::BrowserError;
use crate::domain::policy::NavigationPolicy;
use chromiumoxide::Page;
use chromiumoxide::cdp::browser_protocol::fetch::{
    ContinueRequestParams, EnableParams, EventRequestPaused, FailRequestParams, RequestPattern,
    RequestStage,
};
use chromiumoxide::cdp::browser_protocol::network::{ErrorReason, ResourceType};
use futures_util::StreamExt;
use tokio::task::AbortHandle;
use url::Url;

/// Starts guarding `page`; abort the returned handle when the tab closes.
pub async fn guard(page: &Page, policy: NavigationPolicy) -> Result<AbortHandle, BrowserError> {
    let failed = |e: chromiumoxide::error::CdpError| BrowserError::Page(e.to_string());
    let mut paused = page
        .event_listener::<EventRequestPaused>()
        .await
        .map_err(failed)?;
    let documents = RequestPattern {
        url_pattern: Some("*".into()),
        resource_type: Some(ResourceType::Document),
        request_stage: Some(RequestStage::Request),
    };
    page.execute(EnableParams {
        patterns: Some(vec![documents]),
        handle_auth_requests: None,
    })
    .await
    .map_err(failed)?;
    let page = page.clone();
    let task = tokio::spawn(async move {
        while let Some(event) = paused.next().await {
            let allowed = match Url::parse(&event.request.url) {
                Ok(url) => match policy.check(&url).await {
                    Ok(()) => true,
                    Err(error) => {
                        tracing::info!(%error, "browser navigation refused");
                        false
                    }
                },
                Err(_) => false,
            };
            let id = event.request_id.clone();
            let sent = if allowed {
                page.execute(ContinueRequestParams::new(id)).await.map(drop)
            } else {
                let fail = FailRequestParams::new(id, ErrorReason::BlockedByClient);
                page.execute(fail).await.map(drop)
            };
            if let Err(error) = sent {
                tracing::debug!(%error, "cannot release a paused request");
            }
        }
    });
    Ok(task.abort_handle())
}
