//! Which addresses the browser may open: the host rules first, then the
//! address guard for everything they leave open.

use crate::domain::error::BrowserError;
use crate::domain::hosts::{HostRules, Verdict};
use crate::domain::ports::NavigationGuard;
use std::sync::Arc;
use url::Url;

/// The navigation policy every top-level and frame navigation passes.
#[derive(Clone)]
pub struct NavigationPolicy {
    rules: HostRules,
    guard: Arc<dyn NavigationGuard>,
}

impl NavigationPolicy {
    /// A policy of `rules` over `guard`.
    pub fn new(rules: HostRules, guard: Arc<dyn NavigationGuard>) -> Self {
        Self { rules, guard }
    }

    /// `Ok` when `url` may be opened.
    pub async fn check(&self, url: &Url) -> Result<(), BrowserError> {
        match self.rules.verdict(url) {
            Verdict::Trusted => Ok(()),
            Verdict::Blocked => Err(BrowserError::Refused(format!(
                "{} is blocked or not an http(s) address",
                shown(url)
            ))),
            Verdict::Check => self
                .guard
                .check(url)
                .await
                .map_err(|reason| BrowserError::Refused(format!("{}: {reason}", shown(url)))),
        }
    }

    /// Parses and checks an address the model or the dashboard gave.
    pub async fn parse(&self, text: &str) -> Result<Url, BrowserError> {
        let text = text.trim();
        let with_scheme = if text.contains("://") || text.starts_with("about:") {
            text.to_owned()
        } else {
            format!("https://{text}")
        };
        let url = Url::parse(&with_scheme)
            .map_err(|_| BrowserError::Invalid(format!("{text:?} is not an address")))?;
        self.check(&url).await?;
        Ok(url)
    }
}

/// The scheme and host only: queries may carry tokens and never reach logs
/// or errors.
pub fn shown(url: &Url) -> String {
    match url.host_str() {
        Some(host) => format!("{}://{host}", url.scheme()),
        None => url.scheme().to_owned(),
    }
}
