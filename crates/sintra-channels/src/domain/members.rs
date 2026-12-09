//! Remembers how many people are in each group, so a reply's audience is known
//! without asking the platform on every message. Shared by the chat adapters.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// How long a member count is trusted.
const FRESH_FOR: Duration = Duration::from_secs(600);

/// Cached member counts of groups, keyed by the platform's group id.
pub(crate) struct MemberCounts<K> {
    known: Mutex<HashMap<K, (Option<usize>, Instant)>>,
}

impl<K> Default for MemberCounts<K> {
    fn default() -> Self {
        Self {
            known: Mutex::new(HashMap::new()),
        }
    }
}

impl<K: Eq + Hash> MemberCounts<K> {
    /// The cached count of `group`, or the one `fetch` reports. A failed
    /// fetch (`None`) is cached too, so an unknown size is not re-asked on
    /// every message.
    pub(crate) async fn people<F>(&self, group: K, fetch: impl FnOnce() -> F) -> Option<usize>
    where
        F: Future<Output = Option<usize>>,
    {
        if let Some((count, at)) = self.lock().get(&group)
            && at.elapsed() < FRESH_FOR
        {
            return *count;
        }
        let count = fetch().await;
        self.lock().insert(group, (count, Instant::now()));
        count
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<K, (Option<usize>, Instant)>> {
        self.known
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}
