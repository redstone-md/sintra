//! Signs a ChatGPT account in from the dashboard with a device code.

use crate::domain::chatgpt::{ChatgptStatusDto, DevicePollDto, DeviceStartDto, DeviceState};
use crate::domain::error::GatewayError;
use sintra_llm::{AuthError, ChatgptSession, DeviceLogin, DevicePoll};
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex;

/// A device sign-in started from the dashboard.
struct Pending {
    login: DeviceLogin,
    next_poll: Instant,
}

/// `/auth/chatgpt` use cases. The device auth id and the tokens stay on the
/// server; the browser only sees the user code and the account email and plan.
pub struct ChatgptAuthService {
    session: Arc<ChatgptSession>,
    pending: Mutex<Option<Pending>>,
}

impl ChatgptAuthService {
    /// Creates the service over the session the providers use.
    pub fn new(session: Arc<ChatgptSession>) -> Self {
        Self {
            session,
            pending: Mutex::new(None),
        }
    }

    /// The signed-in account.
    pub async fn status(&self) -> Result<ChatgptStatusDto, GatewayError> {
        Ok(ChatgptStatusDto {
            account: self.session.account()?,
            pending: self.pending.lock().await.is_some(),
        })
    }

    /// Starts a device sign-in, replacing one in progress.
    pub async fn start(&self) -> Result<DeviceStartDto, GatewayError> {
        let login = self.session.oauth().start_device_login().await?;
        let started = DeviceStartDto {
            verification_url: login.verification_url.clone(),
            user_code: login.user_code.clone(),
            interval_secs: login.interval.as_secs(),
            expires_in_secs: sintra_llm::DEVICE_CODE_LIFETIME.as_secs(),
        };
        *self.pending.lock().await = Some(Pending {
            next_poll: Instant::now() + login.interval,
            login,
        });
        Ok(started)
    }

    /// Checks the sign-in. The auth server is asked at most once per its
    /// interval, however often the dashboard polls.
    pub async fn poll(&self) -> Result<DevicePollDto, GatewayError> {
        let mut pending = self.pending.lock().await;
        let Some(current) = pending.as_mut() else {
            let account = self.session.account()?;
            let state = if account.is_some() {
                DeviceState::SignedIn
            } else {
                DeviceState::Idle
            };
            return Ok(DevicePollDto { state, account });
        };
        if Instant::now() < current.next_poll {
            return Ok(DevicePollDto {
                state: DeviceState::Pending,
                account: None,
            });
        }
        match self.session.oauth().poll_device_login(&current.login).await {
            Ok(DevicePoll::Pending) => {
                current.next_poll = Instant::now() + current.login.interval;
                Ok(DevicePollDto {
                    state: DeviceState::Pending,
                    account: None,
                })
            }
            Ok(DevicePoll::Done(tokens)) => {
                *pending = None;
                self.session.sign_in(&tokens)?;
                tracing::info!("chatgpt account signed in from the dashboard");
                Ok(DevicePollDto {
                    state: DeviceState::SignedIn,
                    account: Some(tokens.account()),
                })
            }
            Err(AuthError::CodeExpired) => {
                *pending = None;
                Ok(DevicePollDto {
                    state: DeviceState::Expired,
                    account: None,
                })
            }
            // A network hiccup keeps the sign-in; a refusal ends it.
            Err(error @ AuthError::Network(_)) => Err(error.into()),
            Err(error) => {
                *pending = None;
                Err(error.into())
            }
        }
    }

    /// Signs out and drops a sign-in in progress.
    pub async fn sign_out(&self) -> Result<(), GatewayError> {
        *self.pending.lock().await = None;
        self.session.sign_out()?;
        tracing::info!("chatgpt account signed out from the dashboard");
        Ok(())
    }
}
