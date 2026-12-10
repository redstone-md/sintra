//! The address guard of `web.fetch`, applied to browser navigations: only
//! public addresses, unless `[browser] allowed_hosts` names the host.

use crate::builtin::web::{check_url, vet};
use async_trait::async_trait;
use sintra_browser::NavigationGuard;
use url::{Host, Url};

/// Refuses private, local and reserved addresses, before DNS and after it.
#[derive(Debug, Clone, Copy, Default)]
pub struct PublicAddressGuard;

#[async_trait]
impl NavigationGuard for PublicAddressGuard {
    async fn check(&self, url: &Url) -> Result<(), String> {
        check_url(url).map_err(|refusal| refusal.message().to_owned())?;
        let Some(Host::Domain(name)) = url.host() else {
            // IP literals were checked above.
            return Ok(());
        };
        let port = url.port_or_known_default().unwrap_or(443);
        let addrs = tokio::net::lookup_host((name, port))
            .await
            .map_err(|_| format!("{name} has no address"))?
            .collect();
        vet(name, addrs).map(drop).map_err(|e| e.to_string())
    }
}
