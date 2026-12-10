//! What the browser needs from the rest of Sintra.

use async_trait::async_trait;
use url::Url;

/// Decides whether an address that no configured host rule covers may be
/// opened. Sintra's implementation refuses private, local and reserved
/// addresses, the same guard `web.fetch` uses.
#[async_trait]
pub trait NavigationGuard: Send + Sync {
    /// `Ok` when `url` may be opened, else the reason for the model.
    async fn check(&self, url: &Url) -> Result<(), String>;
}
