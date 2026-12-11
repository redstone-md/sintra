//! Accounts that wrote to Sintra but `acl.toml` does not list, so the owner
//! can add them from the dashboard instead of copying ids from the log.

use crate::domain::account::Account;
use serde::Serialize;
use std::sync::Mutex;
use std::time::SystemTime;

/// Accounts kept; the one seen longest ago is dropped first.
pub const MAX_UNKNOWN: usize = 50;

/// One unlisted account. Message text is never kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct UnknownAccount {
    /// `<channel>:<user id>`, ready for `accounts` in `acl.toml`.
    pub account: String,
    /// The channel, such as `telegram`.
    pub channel: String,
    /// The display name the platform reported.
    pub name: String,
    /// First message, in seconds since the Unix epoch.
    pub first_seen: u64,
    /// Latest message, in seconds since the Unix epoch.
    pub last_seen: u64,
    /// Messages ignored so far.
    pub messages: u32,
}

/// A small in-memory list, emptied by a restart.
#[derive(Debug, Default)]
pub struct UnknownAccounts {
    seen: Mutex<Vec<UnknownAccount>>,
}

impl UnknownAccounts {
    /// An empty list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Notes a message from `account`, shown as `name`.
    pub fn record(&self, account: &Account, name: &str) {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |d| d.as_secs());
        let key = format!("{}:{}", account.channel(), account.user());
        let mut seen = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = seen.iter_mut().find(|entry| entry.account == key) {
            entry.last_seen = now;
            entry.messages = entry.messages.saturating_add(1);
            entry.name = name.to_owned();
            return;
        }
        if seen.len() >= MAX_UNKNOWN
            && let Some(oldest) = seen
                .iter()
                .enumerate()
                .min_by_key(|(_, entry)| entry.last_seen)
                .map(|(index, _)| index)
        {
            seen.swap_remove(oldest);
        }
        seen.push(UnknownAccount {
            account: key,
            channel: account.channel().to_string(),
            name: name.to_owned(),
            first_seen: now,
            last_seen: now,
            messages: 1,
        });
    }

    /// The accounts, latest first.
    pub fn list(&self) -> Vec<UnknownAccount> {
        let mut seen = self.seen.lock().unwrap_or_else(|e| e.into_inner()).clone();
        seen.sort_by_key(|entry| std::cmp::Reverse(entry.last_seen));
        seen
    }

    /// Drops `account` (`<channel>:<id>`) from the list; whether it was there.
    pub fn forget(&self, account: &str) -> bool {
        let mut seen = self.seen.lock().unwrap_or_else(|e| e.into_inner());
        let before = seen.len();
        seen.retain(|entry| entry.account != account);
        seen.len() != before
    }
}
