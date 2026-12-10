//! Play requests waiting for their search, in the order they were made.

use crate::domain::query::MusicQuery;
use sintra_shared::DomainError;
use std::collections::VecDeque;

/// Identifies one request in a [`PendingQueue`].
pub type RequestId = u64;

/// A request whose search is over, handed on in request order.
#[derive(Debug)]
pub enum Released<M, T> {
    /// Found something playable.
    Ready {
        /// What was asked.
        query: MusicQuery,
        /// Who asked and where to answer.
        meta: M,
        /// What was found.
        item: T,
    },
    /// Found nothing playable.
    Failed {
        /// What was asked.
        query: MusicQuery,
        /// Who asked and where to answer.
        meta: M,
        /// Why.
        error: DomainError,
    },
}

struct Entry<M, T> {
    id: RequestId,
    query: MusicQuery,
    meta: M,
    outcome: Option<Result<T, DomainError>>,
}

/// Requests in order. A search that finishes early waits for the ones made
/// before it, so the play queue keeps the order people asked in.
pub struct PendingQueue<M, T> {
    next: RequestId,
    entries: VecDeque<Entry<M, T>>,
}

impl<M, T> Default for PendingQueue<M, T> {
    fn default() -> Self {
        Self {
            next: 1,
            entries: VecDeque::new(),
        }
    }
}

impl<M, T> PendingQueue<M, T> {
    /// Adds a request at the end; returns its id.
    pub fn push(&mut self, query: MusicQuery, meta: M) -> RequestId {
        let id = self.next;
        self.next += 1;
        self.entries.push_back(Entry {
            id,
            query,
            meta,
            outcome: None,
        });
        id
    }

    /// Records the outcome of request `id` and returns the requests now
    /// free to go on, oldest first. A cleared request's outcome is ignored.
    pub fn settle(
        &mut self,
        id: RequestId,
        outcome: Result<T, DomainError>,
    ) -> Vec<Released<M, T>> {
        let Some(entry) = self.entries.iter_mut().find(|e| e.id == id) else {
            return Vec::new();
        };
        entry.outcome = Some(outcome);
        let mut released = Vec::new();
        while self.entries.front().is_some_and(|e| e.outcome.is_some()) {
            let Some(Entry {
                query,
                meta,
                outcome: Some(outcome),
                ..
            }) = self.entries.pop_front()
            else {
                break;
            };
            released.push(match outcome {
                Ok(item) => Released::Ready { query, meta, item },
                Err(error) => Released::Failed { query, meta, error },
            });
        }
        released
    }

    /// Drops every request; returns how many there were.
    pub fn clear(&mut self) -> usize {
        let count = self.entries.len();
        self.entries.clear();
        count
    }

    /// Requests not yet handed on.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing waits.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// What each waiting request asked for, oldest first.
    pub fn queries(&self) -> Vec<&MusicQuery> {
        self.entries.iter().map(|e| &e.query).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{PendingQueue, Released};
    use crate::domain::query::MusicQuery;
    use sintra_shared::DomainError;

    fn names(released: Vec<Released<(), &str>>) -> Vec<String> {
        released
            .into_iter()
            .map(|r| match r {
                Released::Ready { item, .. } => item.to_owned(),
                Released::Failed { query, .. } => format!("failed {}", query.text),
            })
            .collect()
    }

    #[test]
    fn a_search_that_ends_early_waits_for_older_ones() {
        let mut queue = PendingQueue::default();
        let a = queue.push(MusicQuery::new("a"), ());
        let b = queue.push(MusicQuery::new("b"), ());
        let c = queue.push(MusicQuery::new("c"), ());
        assert!(queue.settle(c, Ok("C")).is_empty());
        assert!(
            queue
                .settle(b, Err(DomainError::invalid("none")))
                .is_empty()
        );
        assert_eq!(names(queue.settle(a, Ok("A"))), ["A", "failed b", "C"]);
        assert!(queue.is_empty());
        let d = queue.push(MusicQuery::new("d"), ());
        queue.clear();
        assert!(queue.settle(d, Ok("D")).is_empty());
    }
}
