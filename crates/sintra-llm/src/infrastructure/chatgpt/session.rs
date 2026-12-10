//! The signed-in ChatGPT account: tokens on disk, refreshed once for all turns.

use crate::domain::auth::AuthError;
use crate::infrastructure::chatgpt::oauth::ChatgptOAuth;
use crate::infrastructure::chatgpt::unix_now;
use sintra_config::{ChatgptAccount, ChatgptAuthStore, ChatgptTokens};
use tokio::sync::Mutex;

/// Hands out valid tokens. Concurrent turns that find them expiring, or
/// rejected with HTTP 401, wait on one lock, so the refresh token (which
/// rotates on use) is spent once.
pub struct ChatgptSession {
    store: ChatgptAuthStore,
    oauth: ChatgptOAuth,
    refreshing: Mutex<()>,
}

impl ChatgptSession {
    /// Creates the session over the auth file.
    pub fn new(store: ChatgptAuthStore, oauth: ChatgptOAuth) -> Self {
        Self {
            store,
            oauth,
            refreshing: Mutex::new(()),
        }
    }

    /// Token requests, for signing in.
    pub fn oauth(&self) -> &ChatgptOAuth {
        &self.oauth
    }

    /// The signed-in account, without tokens.
    pub fn account(&self) -> Result<Option<ChatgptAccount>, AuthError> {
        Ok(self.store.load()?.map(|tokens| tokens.account()))
    }

    /// Stores the tokens of a completed sign-in.
    pub fn sign_in(&self, tokens: &ChatgptTokens) -> Result<(), AuthError> {
        Ok(self.store.save(tokens)?)
    }

    /// Forgets the account.
    pub fn sign_out(&self) -> Result<(), AuthError> {
        Ok(self.store.clear()?)
    }

    /// Tokens valid for a while longer, refreshed first when they are not.
    pub async fn current(&self) -> Result<ChatgptTokens, AuthError> {
        let tokens = self.load()?;
        if !tokens.needs_refresh(unix_now()) {
            return Ok(tokens);
        }
        let _guard = self.refreshing.lock().await;
        // Another turn may have refreshed while this one waited.
        let tokens = self.load()?;
        if !tokens.needs_refresh(unix_now()) {
            return Ok(tokens);
        }
        self.refresh(&tokens).await
    }

    /// New tokens after the backend rejected `rejected_access`, unless another
    /// turn already replaced it.
    pub async fn after_rejection(&self, rejected_access: &str) -> Result<ChatgptTokens, AuthError> {
        let _guard = self.refreshing.lock().await;
        let tokens = self.load()?;
        if tokens.access_token != rejected_access {
            return Ok(tokens);
        }
        self.refresh(&tokens).await
    }

    async fn refresh(&self, tokens: &ChatgptTokens) -> Result<ChatgptTokens, AuthError> {
        let fresh = self.oauth.refresh(tokens).await?;
        self.store.save(&fresh)?;
        tracing::info!(expires_at = fresh.expires_at, "chatgpt tokens refreshed");
        Ok(fresh)
    }

    fn load(&self) -> Result<ChatgptTokens, AuthError> {
        self.store.load()?.ok_or(AuthError::NotSignedIn)
    }
}
