//! Summaries made after a turn, off the path of the next answer.
//!
//! A turn that ends over the soft budget starts a summary of a copy of the
//! history. When it is ready it waits here; the next turn of the
//! conversation swaps it in before it runs, but only while the history still
//! starts with the messages that were summarized. A turn never waits for a
//! summary in progress: it uses whatever is ready.

use crate::application::compaction::Compactor;
use sintra_llm::{Message, ProviderChain};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use tokio::task::JoinHandle;

/// A summary waiting for the next turn.
struct Ready {
    /// The messages it replaces.
    prefix: Vec<Message>,
    /// The summary note.
    note: Message,
}

enum Slot {
    /// A summary is being written.
    Running,
    /// A summary is ready.
    Ready(Ready),
}

/// Background summaries by conversation key.
#[derive(Clone)]
pub(crate) struct BackgroundCompaction {
    compactor: Compactor,
    slots: Arc<Mutex<HashMap<String, Slot>>>,
}

impl BackgroundCompaction {
    pub(crate) fn new(compactor: Compactor) -> Self {
        Self {
            compactor,
            slots: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Swaps a ready summary of `key` into `history`. Returns whether it did;
    /// a summary of messages the history no longer starts with is dropped.
    pub(crate) fn apply(&self, key: &str, history: &mut Vec<Message>) -> bool {
        let mut slots = self.lock();
        let ready = match slots.remove(key) {
            Some(Slot::Ready(ready)) => ready,
            Some(running) => {
                slots.insert(key.to_owned(), running);
                return false;
            }
            None => return false,
        };
        if !history.starts_with(&ready.prefix) {
            tracing::debug!(%key, "dropped a summary of a history that changed");
            return false;
        }
        history.splice(..ready.prefix.len(), [ready.note]);
        true
    }

    /// Starts summarizing `history` of `key` unless a summary of it is
    /// already being written or waiting. Returns the task, for tests.
    pub(crate) fn start(
        &self,
        key: &str,
        chain: Arc<ProviderChain>,
        history: Vec<Message>,
    ) -> Option<JoinHandle<()>> {
        {
            let mut slots = self.lock();
            if slots.contains_key(key) {
                return None;
            }
            slots.insert(key.to_owned(), Slot::Running);
        }
        let this = self.clone();
        let key = key.to_owned();
        Some(tokio::spawn(async move {
            let folded = this.compactor.fold(&chain, &history).await;
            let mut slots = this.lock();
            match folded {
                Some(folded) => {
                    let ready = Ready {
                        prefix: history[..folded.split].to_vec(),
                        note: folded.note,
                    };
                    tracing::debug!(%key, folded = folded.split, "a background summary is ready");
                    slots.insert(key, Slot::Ready(ready));
                }
                None => {
                    slots.remove(&key);
                }
            }
        }))
    }

    /// Drops what is kept for `key`, after `/clear`.
    pub(crate) fn forget(&self, key: &str) {
        self.lock().remove(key);
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<String, Slot>> {
        self.slots.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
