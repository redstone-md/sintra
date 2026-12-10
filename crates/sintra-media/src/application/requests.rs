//! Play requests answered at once and searched in the background.
//!
//! A search runs yt-dlp or asks radio directories and takes seconds; a chat
//! reply or an LLM turn must not wait for it. [`RequestQueue::submit`]
//! records the request and returns; the search runs in a task, at most
//! `concurrency` at a time, and its outcome comes out of the receiver
//! returned by [`RequestQueue::new`] in the order the requests were made.

use crate::domain::pending::{PendingQueue, Released};
use crate::domain::query::MusicQuery;
use crate::domain::recent::Recent;
use sintra_shared::DomainError;
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::sync::{Semaphore, mpsc};
use tokio::task::AbortHandle;

/// The answer to a submitted request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Submitted {
    /// Searching; `waiting` requests, this one included, are not resolved yet.
    Accepted {
        /// Requests waiting for their search, this one last.
        waiting: usize,
    },
    /// The same person asked for the same thing moments ago; nothing added.
    Duplicate,
}

struct State<M, T> {
    pending: PendingQueue<M, T>,
    tasks: Vec<AbortHandle>,
    recent: Recent<(String, String)>,
}

/// Ordered background searches with bounded concurrency.
pub struct RequestQueue<M, T> {
    state: Arc<Mutex<State<M, T>>>,
    permits: Arc<Semaphore>,
    released: mpsc::UnboundedSender<Released<M, T>>,
    capacity: usize,
}

impl<M: Send + 'static, T: Send + 'static> RequestQueue<M, T> {
    /// A queue running at most `concurrency` searches, holding at most
    /// `capacity` unresolved requests, and ignoring a repeat of the same
    /// request by the same person within `repeat_window`.
    pub fn new(
        concurrency: usize,
        capacity: usize,
        repeat_window: Duration,
    ) -> (Self, mpsc::UnboundedReceiver<Released<M, T>>) {
        let (released, receiver) = mpsc::unbounded_channel();
        let queue = Self {
            state: Arc::new(Mutex::new(State {
                pending: PendingQueue::default(),
                tasks: Vec::new(),
                recent: Recent::new(repeat_window),
            })),
            permits: Arc::new(Semaphore::new(concurrency.max(1))),
            released,
            capacity: capacity.max(1),
        };
        (queue, receiver)
    }

    /// Records the request of `owner` and starts `search` in the background.
    /// Returns before the search ends. Fails when too many requests wait.
    pub fn submit<F>(
        &self,
        owner: &str,
        query: MusicQuery,
        meta: M,
        search: F,
    ) -> Result<Submitted, DomainError>
    where
        F: Future<Output = Result<T, DomainError>> + Send + 'static,
    {
        let mut state = lock(&self.state);
        let key = (owner.to_owned(), request_key(&query));
        if state.recent.repeat(key, Instant::now()) {
            return Ok(Submitted::Duplicate);
        }
        if state.pending.len() >= self.capacity {
            return Err(DomainError::invalid(
                "too many requests are already being searched",
            ));
        }
        let id = state.pending.push(query, meta);
        let waiting = state.pending.len();
        let shared = self.state.clone();
        let permits = self.permits.clone();
        let released = self.released.clone();
        let task = tokio::spawn(async move {
            let outcome = match permits.acquire_owned().await {
                Ok(_permit) => search.await,
                Err(_) => Err(DomainError::unavailable("the player is closing")),
            };
            // Sent under the lock, so outcomes leave in request order even
            // when two searches end at once.
            let mut state = lock(&shared);
            for item in state.pending.settle(id, outcome) {
                let _ = released.send(item);
            }
        });
        state.tasks.retain(|t| !t.is_finished());
        state.tasks.push(task.abort_handle());
        Ok(Submitted::Accepted { waiting })
    }

    /// Cancels every unresolved request; returns how many there were.
    pub fn clear(&self) -> usize {
        let mut state = lock(&self.state);
        for task in state.tasks.drain(..) {
            task.abort();
        }
        state.recent.clear();
        state.pending.clear()
    }

    /// What the unresolved requests asked for, oldest first.
    pub fn queries(&self) -> Vec<MusicQuery> {
        lock(&self.state)
            .pending
            .queries()
            .into_iter()
            .cloned()
            .collect()
    }

    /// Unresolved requests.
    pub fn len(&self) -> usize {
        lock(&self.state).pending.len()
    }

    /// Whether nothing is being searched.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl<M, T> Drop for RequestQueue<M, T> {
    fn drop(&mut self) {
        for task in lock(&self.state).tasks.drain(..) {
            task.abort();
        }
    }
}

fn lock<M, T>(state: &Mutex<State<M, T>>) -> MutexGuard<'_, State<M, T>> {
    state.lock().unwrap_or_else(|p| p.into_inner())
}

/// Requests that differ only in case and spacing are the same request.
fn request_key(query: &MusicQuery) -> String {
    let words = query.text.split_whitespace().collect::<Vec<_>>().join(" ");
    format!("{:?}|{}", query.source, words.to_lowercase())
}

#[cfg(test)]
mod tests {
    use super::{RequestQueue, Submitted};
    use crate::domain::pending::Released;
    use crate::domain::query::MusicQuery;
    use std::time::Duration;
    use tokio::sync::oneshot;

    #[tokio::test]
    async fn submit_returns_before_the_search_ends() {
        let (queue, mut released) = RequestQueue::<u8, &str>::new(2, 8, Duration::from_secs(5));
        let (found, search) = oneshot::channel::<&str>();
        let submitted = queue.submit("u", MusicQuery::new("jazz"), 7, async move {
            Ok(search.await.unwrap_or("closed"))
        });
        assert_eq!(submitted.unwrap(), Submitted::Accepted { waiting: 1 });
        assert!(released.try_recv().is_err());
        assert_eq!(
            queue.submit("u", MusicQuery::new(" Jazz "), 7, async { Ok("again") }),
            Ok(Submitted::Duplicate)
        );
        found.send("Jazz FM").unwrap();
        match released.recv().await {
            Some(Released::Ready { item, meta, .. }) => assert_eq!((item, meta), ("Jazz FM", 7)),
            other => panic!("unexpected {other:?}"),
        }
    }

    #[tokio::test]
    async fn clearing_cancels_the_searches() {
        let (queue, _released) = RequestQueue::<(), ()>::new(1, 8, Duration::from_secs(5));
        let (found, search) = oneshot::channel::<()>();
        queue
            .submit("u", MusicQuery::new("rock"), (), async move {
                search.await.ok();
                Ok(())
            })
            .unwrap();
        tokio::task::yield_now().await;
        assert_eq!(queue.clear(), 1);
        for _ in 0..10 {
            tokio::task::yield_now().await;
        }
        assert!(found.is_closed());
    }
}
