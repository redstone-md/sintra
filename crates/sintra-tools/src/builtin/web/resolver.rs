//! DNS for `web.fetch`: a name is resolved once, refused when any of its
//! addresses is not public, and the connection uses exactly the addresses
//! checked here, so a rebinding DNS server cannot swap them afterwards.

use super::guard::is_public;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use std::io;
use std::net::SocketAddr;

/// The resolver the fetch client connects through.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct GuardedResolver;

impl Resolve for GuardedResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addrs: Vec<SocketAddr> =
                tokio::net::lookup_host((host.as_str(), 0)).await?.collect();
            vet(&host, addrs).map_err(Into::into)
        })
    }
}

/// The addresses, or an error when there are none or one is not public.
/// All must pass: a client trying them in turn would reach a private one.
pub(crate) fn vet(host: &str, addrs: Vec<SocketAddr>) -> Result<Addrs, io::Error> {
    if addrs.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("{host} has no address"),
        ));
    }
    if addrs.iter().any(|addr| !is_public(addr.ip())) {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("{host} resolves to a private address"),
        ));
    }
    Ok(Box::new(addrs.into_iter()))
}

#[cfg(test)]
mod tests {
    use super::vet;
    use std::net::SocketAddr;

    #[test]
    fn a_name_with_any_private_address_is_refused() {
        let addr = |text: &str| text.parse::<SocketAddr>().unwrap();
        assert!(vet("example.org", vec![addr("93.184.216.34:0")]).is_ok());
        let mixed = vec![addr("93.184.216.34:0"), addr("[fd00::1]:0")];
        assert!(vet("rebind.example", mixed).is_err());
        assert!(vet("empty.example", Vec::new()).is_err());
    }
}
