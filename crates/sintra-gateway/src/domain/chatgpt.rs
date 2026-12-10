//! The `/auth/chatgpt` responses. Tokens and the account id are never part
//! of them.

use serde::Serialize;
use sintra_config::ChatgptAccount;

/// `GET /auth/chatgpt`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ChatgptStatusDto {
    /// The signed-in account, or `None`.
    pub account: Option<ChatgptAccount>,
    /// A device sign-in is waiting for the user.
    pub pending: bool,
}

/// `POST /auth/chatgpt/device`: what the user needs to confirm the sign-in.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DeviceStartDto {
    /// Page to open.
    pub verification_url: String,
    /// Code to enter there.
    pub user_code: String,
    /// Seconds between polls.
    pub interval_secs: u64,
    /// Seconds until the code expires.
    pub expires_in_secs: u64,
}

/// State of a device sign-in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DeviceState {
    /// No sign-in was started.
    Idle,
    /// Waiting for the user to enter the code.
    Pending,
    /// Signed in.
    SignedIn,
    /// The code expired; start again.
    Expired,
}

/// `GET /auth/chatgpt/device`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DevicePollDto {
    /// Where the sign-in stands.
    pub state: DeviceState,
    /// The account once signed in.
    pub account: Option<ChatgptAccount>,
}
