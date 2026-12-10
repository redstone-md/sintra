//! Device-code sign-in for machines without a browser (`codex login
//! --device-auth`). OpenAI's flow is its own, not RFC 8628: the user enters a
//! code at `auth.openai.com/codex/device`, and polling yields an authorization
//! code with its PKCE verifier, exchanged like a browser sign-in.

use crate::domain::auth::AuthError;
use crate::infrastructure::chatgpt::oauth::{ChatgptOAuth, ISSUER};
use reqwest::StatusCode;
use serde::Deserialize;
use serde_json::{Value, json};
use sintra_config::ChatgptTokens;
use std::time::{Duration, Instant};

/// How long a user code stays valid.
pub const DEVICE_CODE_LIFETIME: Duration = Duration::from_secs(15 * 60);
const DEFAULT_INTERVAL: Duration = Duration::from_secs(5);

/// A device sign-in in progress. The device auth id stays in this process.
pub struct DeviceLogin {
    /// Page where the user enters the code.
    pub verification_url: String,
    /// Code to enter there.
    pub user_code: String,
    /// Pause between polls.
    pub interval: Duration,
    device_auth_id: String,
    started: Instant,
}

impl DeviceLogin {
    /// Whether the code has expired.
    pub fn expired(&self) -> bool {
        self.started.elapsed() >= DEVICE_CODE_LIFETIME
    }
}

/// The result of one poll.
pub enum DevicePoll {
    /// The user has not confirmed the code yet.
    Pending,
    /// Signed in.
    Done(ChatgptTokens),
}

#[derive(Deserialize)]
struct UserCodeReply {
    device_auth_id: String,
    #[serde(alias = "usercode")]
    user_code: String,
    /// A number or a numeric string, depending on the server version.
    #[serde(default)]
    interval: Value,
}

#[derive(Deserialize)]
struct CodeReply {
    authorization_code: String,
    code_verifier: String,
}

impl ChatgptOAuth {
    /// Requests a user code.
    pub async fn start_device_login(&self) -> Result<DeviceLogin, AuthError> {
        let response = self
            .http()
            .post(format!("{ISSUER}/api/accounts/deviceauth/usercode"))
            .json(&json!({ "client_id": crate::infrastructure::chatgpt::oauth::CLIENT_ID }))
            .send()
            .await
            .map_err(network)?;
        if !response.status().is_success() {
            return Err(AuthError::Refused(format!(
                "device code request failed with HTTP {}",
                response.status().as_u16()
            )));
        }
        let reply: UserCodeReply = response
            .json()
            .await
            .map_err(|_| AuthError::Refused("unexpected device code reply".into()))?;
        let interval = match &reply.interval {
            Value::Number(n) => n.as_u64(),
            Value::String(s) => s.trim().parse().ok(),
            _ => None,
        }
        .filter(|&secs| secs > 0)
        .map_or(DEFAULT_INTERVAL, Duration::from_secs);
        Ok(DeviceLogin {
            verification_url: format!("{ISSUER}/codex/device"),
            user_code: reply.user_code,
            interval,
            device_auth_id: reply.device_auth_id,
            started: Instant::now(),
        })
    }

    /// Asks once whether the user has confirmed the code.
    pub async fn poll_device_login(&self, login: &DeviceLogin) -> Result<DevicePoll, AuthError> {
        if login.expired() {
            return Err(AuthError::CodeExpired);
        }
        let response = self
            .http()
            .post(format!("{ISSUER}/api/accounts/deviceauth/token"))
            .json(&json!({
                "device_auth_id": login.device_auth_id,
                "user_code": login.user_code,
            }))
            .send()
            .await
            .map_err(network)?;
        match response.status() {
            // The Codex CLI treats both as "not confirmed yet".
            StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => return Ok(DevicePoll::Pending),
            status if !status.is_success() => {
                return Err(AuthError::Refused(format!(
                    "device sign-in failed with HTTP {}",
                    status.as_u16()
                )));
            }
            _ => {}
        }
        let reply: CodeReply = response
            .json()
            .await
            .map_err(|_| AuthError::Refused("unexpected device token reply".into()))?;
        let redirect = format!("{ISSUER}/deviceauth/callback");
        let tokens = self
            .exchange(&reply.authorization_code, reply.code_verifier, &redirect)
            .await?;
        Ok(DevicePoll::Done(tokens))
    }

    /// Polls at the server's interval until the user confirms or the code
    /// expires.
    pub async fn wait_device_login(&self, login: &DeviceLogin) -> Result<ChatgptTokens, AuthError> {
        loop {
            tokio::time::sleep(login.interval).await;
            if let DevicePoll::Done(tokens) = self.poll_device_login(login).await? {
                return Ok(tokens);
            }
        }
    }
}

fn network(error: reqwest::Error) -> AuthError {
    AuthError::Network(error.without_url().to_string())
}
