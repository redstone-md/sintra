//! The latest state of every channel, shared with the gateway.

use crate::domain::status::{ChannelState, ChannelStatus};
use sintra_config::ChannelKind;
use std::collections::BTreeMap;
use std::sync::{PoisonError, RwLock};

/// Written by the supervisor, read by `/api/v1/status`.
#[derive(Debug, Default)]
pub struct ChannelStatusBoard {
    statuses: RwLock<BTreeMap<ChannelKind, ChannelStatus>>,
}

impl ChannelStatusBoard {
    /// An empty board: no channel is reported until the supervisor runs.
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a channel's state.
    pub fn set(
        &self,
        kind: ChannelKind,
        enabled: bool,
        state: ChannelState,
        detail: Option<String>,
    ) {
        let status = ChannelStatus {
            id: kind.id(),
            enabled,
            state,
            detail,
        };
        self.statuses
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(kind, status);
    }

    /// The state of one channel.
    pub fn get(&self, kind: ChannelKind) -> Option<ChannelStatus> {
        self.statuses
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .get(&kind)
            .cloned()
    }

    /// Every reported channel, in [`ChannelKind::ALL`] order.
    pub fn snapshot(&self) -> Vec<ChannelStatus> {
        self.statuses
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .values()
            .cloned()
            .collect()
    }
}
