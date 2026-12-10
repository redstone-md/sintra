//! Remembers keys for a short window, to make repeated requests idempotent.

use std::collections::HashMap;
use std::hash::Hash;
use std::time::{Duration, Instant};

/// Keys seen within the last `window`.
#[derive(Debug)]
pub struct Recent<K> {
    window: Duration,
    seen: HashMap<K, Instant>,
}

impl<K: Eq + Hash> Recent<K> {
    /// An empty memory of `window`.
    pub fn new(window: Duration) -> Self {
        Self {
            window,
            seen: HashMap::new(),
        }
    }

    /// Records `key` at `now`; true when it was already seen within the
    /// window, which is then not extended.
    pub fn repeat(&mut self, key: K, now: Instant) -> bool {
        self.seen
            .retain(|_, at| now.saturating_duration_since(*at) < self.window);
        if self.seen.contains_key(&key) {
            return true;
        }
        self.seen.insert(key, now);
        false
    }

    /// Forgets every key.
    pub fn clear(&mut self) {
        self.seen.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::Recent;
    use std::time::{Duration, Instant};

    #[test]
    fn a_key_repeats_only_within_the_window() {
        let mut recent = Recent::new(Duration::from_secs(10));
        let start = Instant::now();
        assert!(!recent.repeat("a", start));
        assert!(recent.repeat("a", start + Duration::from_secs(3)));
        assert!(!recent.repeat("b", start + Duration::from_secs(3)));
        assert!(!recent.repeat("a", start + Duration::from_secs(11)));
    }
}
