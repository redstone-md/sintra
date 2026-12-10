//! The address guard of `web.fetch`: only public unicast addresses may be
//! reached, so a page or a prompt cannot point the fetch at the home
//! network, the Pi itself or a cloud metadata endpoint.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use url::{Host, Url};

/// Whether `ip` is a public unicast address.
pub(crate) fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_public_v4(v4),
        IpAddr::V6(v6) => is_public_v6(v6),
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    let reserved = a == 0                                   // "this" network
        || a == 10                                          // private
        || (a == 100 && (64..=127).contains(&b))            // carrier-grade NAT
        || a == 127                                         // loopback
        || (a == 169 && b == 254)                           // link-local, cloud metadata
        || (a == 172 && (16..=31).contains(&b))             // private
        || (a == 192 && b == 0 && c == 0)                   // IETF protocol assignments
        || (a == 192 && b == 0 && c == 2)                   // documentation
        || (a == 192 && b == 88 && c == 99)                 // 6to4 relay anycast
        || (a == 192 && b == 168)                           // private
        || (a == 198 && (18..=19).contains(&b))             // benchmarking
        || (a == 198 && b == 51 && c == 100)                // documentation
        || (a == 203 && b == 0 && c == 113)                 // documentation
        || a >= 224; // multicast, reserved and broadcast
    !reserved
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    if let Some(v4) = embedded_v4(ip) {
        return is_public_v4(v4);
    }
    let s = ip.segments();
    let reserved = ip.is_unspecified()
        || ip.is_loopback()
        || s[0..6] == [0; 6]                                // IPv4-compatible (deprecated)
        || (s[0] == 0x0064 && s[1] == 0xff9b && s[2] == 1)  // local-use NAT64
        || (s[0] == 0x0100 && s[1..4] == [0; 3])            // discard-only
        || (s[0] == 0x2001 && s[1] == 0)                    // Teredo
        || (s[0] == 0x2001 && s[1] == 0x0db8)               // documentation
        || (s[0] & 0xfe00) == 0xfc00                        // unique local
        || (s[0] & 0xffc0) == 0xfe80                        // link-local
        || (s[0] & 0xffc0) == 0xfec0                        // site-local (deprecated)
        || (s[0] & 0xff00) == 0xff00; // multicast
    !reserved
}

/// The IPv4 address inside an IPv4-mapped, NAT64 or 6to4 address, which
/// reaches that IPv4 host.
fn embedded_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let s = ip.segments();
    let from = |hi: u16, lo: u16| {
        let [a, b] = hi.to_be_bytes();
        let [c, d] = lo.to_be_bytes();
        Ipv4Addr::new(a, b, c, d)
    };
    let mapped = s[0..5] == [0; 5] && s[5] == 0xffff;
    let nat64 = s[0] == 0x0064 && s[1] == 0xff9b && s[2..6] == [0; 4];
    if mapped || nat64 {
        Some(from(s[6], s[7]))
    } else if s[0] == 0x2002 {
        Some(from(s[1], s[2]))
    } else {
        None
    }
}

/// Why a URL may not be fetched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Refusal {
    /// Not `http` or `https`.
    Scheme,
    /// Credentials in the URL.
    Credentials,
    /// No host.
    NoHost,
    /// The host is or resolves to a non-public address.
    Private,
}

impl Refusal {
    /// The reason for the model.
    pub(crate) fn message(&self) -> &'static str {
        match self {
            Self::Scheme => "only http and https links can be fetched",
            Self::Credentials => "links with a user name or password are refused",
            Self::NoHost => "the link has no host",
            Self::Private => "the link points to a private, local or reserved address",
        }
    }
}

/// Checks what can be checked before DNS: scheme, credentials, and the
/// address when the host is an IP literal. Names are checked when they are
/// resolved (see the resolver).
pub(crate) fn check_url(url: &Url) -> Result<(), Refusal> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(Refusal::Scheme);
    }
    if !url.username().is_empty() || url.password().is_some() {
        return Err(Refusal::Credentials);
    }
    match url.host() {
        None => Err(Refusal::NoHost),
        Some(Host::Ipv4(ip)) if !is_public_v4(ip) => Err(Refusal::Private),
        Some(Host::Ipv6(ip)) if !is_public_v6(ip) => Err(Refusal::Private),
        Some(Host::Domain(name)) if is_local_name(name) => Err(Refusal::Private),
        Some(_) => Ok(()),
    }
}

/// Names that only mean something on the local network.
fn is_local_name(name: &str) -> bool {
    let name = name.trim_end_matches('.').to_ascii_lowercase();
    name == "localhost"
        || !name.contains('.')
        || [
            ".localhost",
            ".local",
            ".lan",
            ".home",
            ".internal",
            ".home.arpa",
        ]
        .iter()
        .any(|suffix| name.ends_with(suffix))
}

#[cfg(test)]
mod tests {
    use super::{Refusal, check_url, is_public};
    use std::net::IpAddr;
    use url::Url;

    #[test]
    fn only_public_unicast_addresses_pass() {
        let public = [
            "1.1.1.1",
            "93.184.216.34",
            "2606:4700::1111",
            "64:ff9b::808:808",
        ];
        for ip in public {
            assert!(is_public(ip.parse::<IpAddr>().unwrap()), "{ip}");
        }
        let private = [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "224.0.0.1",
            "255.255.255.255",
            "::1",
            "::",
            "fe80::1",
            "fd00::1",
            "ff02::1",
            "::ffff:127.0.0.1",
            "::ffff:192.168.0.1",
            "64:ff9b::a00:1",
            "2002:c0a8:101::1",
            "2001:db8::1",
            "2001::1",
        ];
        for ip in private {
            assert!(!is_public(ip.parse::<IpAddr>().unwrap()), "{ip}");
        }
    }

    #[test]
    fn urls_are_checked_before_resolution() {
        let check = |url: &str| check_url(&Url::parse(url).unwrap());
        assert_eq!(check("https://example.org/a"), Ok(()));
        assert_eq!(check("file:///etc/passwd"), Err(Refusal::Scheme));
        assert_eq!(
            check("http://user:pw@example.org/"),
            Err(Refusal::Credentials)
        );
        assert_eq!(check("http://127.0.0.1:8080/"), Err(Refusal::Private));
        assert_eq!(check("http://[::ffff:10.0.0.1]/"), Err(Refusal::Private));
        assert_eq!(check("http://2130706433/"), Err(Refusal::Private));
        assert_eq!(check("http://localhost/"), Err(Refusal::Private));
        assert_eq!(check("http://nas.lan/"), Err(Refusal::Private));
    }
}
