//! Remembers how many people are in each group, so a reply's audience is known
//! without asking the platform on every message. Shared by the chat adapters.

use std::collections::HashMap;
use std::hash::Hash;
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;
use tokio::time::Instant;

/// How long a member count is trusted.
const FRESH_FOR: Duration = Duration::from_secs(600);
/// Groups remembered at most; the oldest count makes room for a new one.
const MAX_GROUPS: usize = 1024;

/// Cached member counts of groups, keyed by the platform's group id.
pub(crate) struct MemberCounts<K> {
    known: Mutex<HashMap<K, (usize, Instant)>>,
}

impl<K> Default for MemberCounts<K> {
    fn default() -> Self {
        Self {
            known: Mutex::new(HashMap::new()),
        }
    }
}

impl<K: Eq + Hash + Clone> MemberCounts<K> {
    /// The cached count of `group`, or the one `fetch` reports. A failed
    /// fetch (`None`) is not cached, so a transient error is retried with the
    /// next message instead of leaving the size unknown for minutes.
    pub(crate) async fn people<F>(&self, group: K, fetch: impl FnOnce() -> F) -> Option<usize>
    where
        F: Future<Output = Option<usize>>,
    {
        if let Some((count, at)) = self.lock().get(&group)
            && at.elapsed() < FRESH_FOR
        {
            return Some(*count);
        }
        let count = fetch().await?;
        let mut known = self.lock();
        known.retain(|_, (_, at)| at.elapsed() < FRESH_FOR);
        if known.len() >= MAX_GROUPS
            && let Some(oldest) = known
                .iter()
                .min_by_key(|(_, (_, at))| *at)
                .map(|(group, _)| group.clone())
        {
            known.remove(&oldest);
        }
        known.insert(group, (count, Instant::now()));
        Some(count)
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<K, (usize, Instant)>> {
        self.known
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[cfg(test)]
mod tests {
    use super::{FRESH_FOR, MemberCounts};

    #[tokio::test(start_paused = true)]
    async fn failed_and_expired_counts_are_not_kept() {
        let counts = MemberCounts::default();
        assert_eq!(counts.people(1, || async { None }).await, None);
        assert_eq!(
            counts.people(1, || async { Some(5) }).await,
            Some(5),
            "a failure is asked again"
        );
        assert_eq!(counts.people(1, || async { Some(9) }).await, Some(5));
        tokio::time::advance(FRESH_FOR).await;
        assert_eq!(counts.people(2, || async { Some(3) }).await, Some(3));
        assert_eq!(counts.lock().len(), 1, "group 1 expired and was dropped");
    }
}
