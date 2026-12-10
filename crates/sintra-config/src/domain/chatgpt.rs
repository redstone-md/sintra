//! Tokens of a ChatGPT account signed in for the Codex backend.

use serde::{Deserialize, Serialize};
use std::fmt;

/// OAuth tokens of a signed-in ChatGPT account. They grant access to the
/// subscription, so `Debug` hides them and they never leave the auth file.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatgptTokens {
    /// Bearer token for `chatgpt.com/backend-api/codex`.
    pub access_token: String,
    /// Exchanged for a new access token before this one expires.
    pub refresh_token: String,
    /// When the access token expires, in Unix seconds.
    pub expires_at: u64,
    /// ChatGPT account (workspace) id, sent as `chatgpt-account-id`.
    pub account_id: String,
    /// Account email from the ID token, for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Subscription plan from the ID token (`plus`, `pro`, ...), for display.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plan: Option<String>,
}

impl ChatgptTokens {
    /// Refresh this long before expiry, so a token never expires mid-turn.
    pub const REFRESH_MARGIN_SECS: u64 = 5 * 60;

    /// Whether the access token should be refreshed before use at `now`
    /// (Unix seconds).
    pub fn needs_refresh(&self, now: u64) -> bool {
        now.saturating_add(Self::REFRESH_MARGIN_SECS) >= self.expires_at
    }

    /// What may be shown about the account: no token and no account id.
    pub fn account(&self) -> ChatgptAccount {
        ChatgptAccount {
            email: self.email.clone(),
            plan: self.plan.clone(),
            expires_at: self.expires_at,
        }
    }
}

impl fmt::Debug for ChatgptTokens {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ChatgptTokens")
            .field("expires_at", &self.expires_at)
            .field("email", &self.email)
            .field("plan", &self.plan)
            .finish_non_exhaustive()
    }
}

/// The signed-in account as the CLI and the dashboard show it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatgptAccount {
    /// Account email, when the ID token carried one.
    pub email: Option<String>,
    /// Subscription plan, when the ID token carried one.
    pub plan: Option<String>,
    /// When the current access token expires, in Unix seconds; it is
    /// refreshed automatically.
    pub expires_at: u64,
}

#[cfg(test)]
mod tests {
    use super::ChatgptTokens;

    fn tokens(expires_at: u64) -> ChatgptTokens {
        ChatgptTokens {
            access_token: "access-secret".into(),
            refresh_token: "refresh-secret".into(),
            expires_at,
            account_id: "acc".into(),
            email: Some("a@example.com".into()),
            plan: Some("plus".into()),
        }
    }

    #[test]
    fn refreshes_within_the_margin_before_expiry() {
        let now = 1_000_000;
        assert!(!tokens(now + 3600).needs_refresh(now));
        assert!(tokens(now + 60).needs_refresh(now));
        assert!(tokens(now - 1).needs_refresh(now));
        let shown = format!("{:?}", tokens(now));
        assert!(!shown.contains("secret"), "{shown}");
    }
}
