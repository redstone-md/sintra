//! A running gateway session, closed however the future that owns it ends.

use super::error::domain_error;
use serenity::all::ShardManager;
use sintra_shared::{ChannelId, DomainError};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

/// How long `close` waits for the shards to close before aborting.
pub(super) const STOP_GRACE: Duration = Duration::from_secs(5);

/// The gateway task and its shards.
pub(super) struct Connection {
    shards: Arc<ShardManager>,
    stopping: Arc<AtomicBool>,
    task: JoinHandle<()>,
    closed: bool,
}

impl Connection {
    /// Runs `client` until it fails for good or the connection is closed. A
    /// failure is recorded in `failure` for the supervisor and sent on the
    /// returned receiver for `start`. `stopping` is the flag the client's
    /// handler reads; closing sets it.
    pub(super) fn spawn(
        channel: ChannelId,
        mut client: serenity::Client,
        failure: Arc<Mutex<Option<String>>>,
        stopping: Arc<AtomicBool>,
    ) -> (Self, oneshot::Receiver<DomainError>) {
        let shards = client.shard_manager.clone();
        let (ended, on_end) = oneshot::channel();
        let closing = stopping.clone();
        let task = tokio::spawn(async move {
            let result = client.start().await;
            if closing.load(Ordering::SeqCst) {
                return;
            }
            let error = match result {
                Err(error) => domain_error(&error),
                Ok(()) => DomainError::unavailable("the Discord connection closed"),
            };
            tracing::warn!(channel = %channel, reason = %error.message(), "discord gateway stopped");
            *failure.lock().unwrap_or_else(|p| p.into_inner()) = Some(error.message().to_owned());
            // `start` has returned already when the gateway fails later.
            let _ = ended.send(error);
        });
        let connection = Self {
            shards,
            stopping,
            task,
            closed: false,
        };
        (connection, on_end)
    }

    /// Closes the shards, waiting a little for a clean close before aborting.
    /// A shard serenity starts later closes itself through the handler.
    pub(super) async fn close(mut self) {
        self.stopping.store(true, Ordering::SeqCst);
        let shards = self.shards.clone();
        let task = &mut self.task;
        let closed = async {
            shards.shutdown_all().await;
            let _ = task.await;
        };
        if tokio::time::timeout(STOP_GRACE, closed).await.is_err() {
            self.task.abort();
        }
        self.closed = true;
    }
}

impl Drop for Connection {
    fn drop(&mut self) {
        if self.closed {
            return;
        }
        // `start` or `stop` was cancelled midway, for example by the supervisor's
        // timeout. A gateway left running would answer every message a second
        // time next to the one the supervisor starts after it.
        self.stopping.store(true, Ordering::SeqCst);
        self.task.abort();
        let shards = self.shards.clone();
        if let Ok(runtime) = tokio::runtime::Handle::try_current() {
            runtime.spawn(async move { shards.shutdown_all().await });
        }
    }
}
