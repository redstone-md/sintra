//! Claims of the tokens auth.openai.com issues.
//!
//! Signatures are not verified: the tokens arrive straight from the token
//! endpoint over TLS, or from the user's own Codex CLI file, and are only read
//! for the account id, email, plan and expiry. Nothing here grants access;
//! the Codex backend checks the token itself.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use serde_json::Value;

/// Namespace of OpenAI's own claims.
const AUTH_CLAIM: &str = "https://api.openai.com/auth";
const PROFILE_CLAIM: &str = "https://api.openai.com/profile";

/// What Sintra reads from an ID or access token.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Claims {
    /// `chatgpt_account_id`, sent as the `chatgpt-account-id` header.
    pub(crate) account_id: Option<String>,
    /// The account email.
    pub(crate) email: Option<String>,
    /// `chatgpt_plan_type`, such as `plus` or `pro`.
    pub(crate) plan: Option<String>,
    /// `exp`, in Unix seconds.
    pub(crate) expires_at: Option<u64>,
}

impl Claims {
    /// Reads a JWT's payload; anything that is not a JWT yields no claims.
    pub(crate) fn read(token: &str) -> Self {
        let Some(payload) = token.split('.').nth(1) else {
            return Self::default();
        };
        let Ok(bytes) = URL_SAFE_NO_PAD.decode(payload.trim_end_matches('=')) else {
            return Self::default();
        };
        let Ok(json) = serde_json::from_slice::<Value>(&bytes) else {
            return Self::default();
        };
        let text = |value: Option<&Value>| {
            value
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        };
        let auth = json.get(AUTH_CLAIM);
        Self {
            account_id: text(auth.and_then(|a| a.get("chatgpt_account_id"))),
            email: text(json.get("email"))
                .or_else(|| text(json.get(PROFILE_CLAIM).and_then(|p| p.get("email")))),
            plan: text(auth.and_then(|a| a.get("chatgpt_plan_type"))),
            expires_at: json.get("exp").and_then(Value::as_u64),
        }
    }

    /// Fills missing fields from `other`.
    pub(crate) fn or(self, other: Claims) -> Self {
        Self {
            account_id: self.account_id.or(other.account_id),
            email: self.email.or(other.email),
            plan: self.plan.or(other.plan),
            expires_at: self.expires_at.or(other.expires_at),
        }
    }
}

#[cfg(test)]
pub(crate) fn fake_jwt(payload: &Value) -> String {
    format!("e30.{}.sig", URL_SAFE_NO_PAD.encode(payload.to_string()))
}

#[cfg(test)]
mod tests {
    use super::{Claims, fake_jwt};
    use serde_json::json;

    #[test]
    fn account_id_email_and_plan_come_from_the_openai_claims() {
        let token = fake_jwt(&json!({
            "exp": 1_900_000_000u64,
            "https://api.openai.com/profile": {"email": "a@example.com"},
            "https://api.openai.com/auth": {
                "chatgpt_account_id": "acc-123",
                "chatgpt_plan_type": "plus"
            }
        }));
        let claims = Claims::read(&token);
        assert_eq!(claims.account_id.as_deref(), Some("acc-123"));
        assert_eq!(claims.email.as_deref(), Some("a@example.com"));
        assert_eq!(claims.plan.as_deref(), Some("plus"));
        assert_eq!(claims.expires_at, Some(1_900_000_000));
        assert_eq!(Claims::read("not a jwt"), Claims::default());
    }
}
