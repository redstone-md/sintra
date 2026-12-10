//! Host rules of `[browser]`: hosts never opened, and private hosts the
//! owner allowed on purpose.

use url::{Host, Url};

/// What the rules say about an address.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Never opened: a blocked host or a scheme other than http(s).
    Blocked,
    /// Opened without the address guard: an allowed host or `about:blank`.
    Trusted,
    /// Up to the address guard.
    Check,
}

/// `allowed_hosts` and `blocked_hosts`, lowercased.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct HostRules {
    allowed: Vec<String>,
    blocked: Vec<String>,
}

impl HostRules {
    /// Rules from the configured lists.
    pub fn new(allowed: &[String], blocked: &[String]) -> Self {
        let clean = |hosts: &[String]| {
            hosts
                .iter()
                .map(|h| h.trim().trim_end_matches('.').to_ascii_lowercase())
                .collect()
        };
        Self {
            allowed: clean(allowed),
            blocked: clean(blocked),
        }
    }

    /// The verdict for `url`. Blocked hosts win over allowed ones.
    pub fn verdict(&self, url: &Url) -> Verdict {
        if url.as_str() == "about:blank" {
            return Verdict::Trusted;
        }
        if !matches!(url.scheme(), "http" | "https") {
            return Verdict::Blocked;
        }
        let host = match url.host() {
            Some(Host::Domain(name)) => name.trim_end_matches('.').to_ascii_lowercase(),
            Some(Host::Ipv4(ip)) => ip.to_string(),
            Some(Host::Ipv6(ip)) => ip.to_string(),
            None => return Verdict::Blocked,
        };
        if covers(&self.blocked, &host) {
            Verdict::Blocked
        } else if covers(&self.allowed, &host) {
            Verdict::Trusted
        } else {
            Verdict::Check
        }
    }
}

/// Whether `host` is one of `list` or a subdomain of one.
fn covers(list: &[String], host: &str) -> bool {
    list.iter().any(|entry| {
        host == entry
            || host
                .strip_suffix(entry.as_str())
                .is_some_and(|rest| rest.ends_with('.'))
    })
}

#[cfg(test)]
mod tests {
    use super::{HostRules, Verdict};
    use url::Url;

    #[test]
    fn blocked_hosts_win_and_allowed_ones_skip_the_guard() {
        let rules = HostRules::new(
            &["127.0.0.1".into(), "Game.LAN".into()],
            &["ads.example".into()],
        );
        let verdict = |url: &str| rules.verdict(&Url::parse(url).unwrap());
        assert_eq!(verdict("http://127.0.0.1:8080/room"), Verdict::Trusted);
        assert_eq!(verdict("http://board.game.lan/"), Verdict::Trusted);
        assert_eq!(verdict("http://notgame.lan/"), Verdict::Check);
        assert_eq!(verdict("https://x.ads.example/"), Verdict::Blocked);
        assert_eq!(verdict("file:///etc/passwd"), Verdict::Blocked);
        assert_eq!(verdict("javascript:alert(1)"), Verdict::Blocked);
        assert_eq!(verdict("about:blank"), Verdict::Trusted);
    }
}
