//! A port for state kept per conversation outside its history, such as the
//! skills switched on in it.

use async_trait::async_trait;

/// State tied to one conversation that `/clear` wipes with its history.
#[async_trait]
pub trait ConversationState: Send + Sync {
    /// Forgets what is kept for conversation `key`; failures are logged,
    /// because the history is already gone.
    async fn forget(&self, key: &str);
}
