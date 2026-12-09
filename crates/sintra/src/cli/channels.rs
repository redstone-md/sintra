//! Channel adapters compiled into this binary.

use sintra_channels::ChannelFactory;
use std::sync::Arc;

/// One factory per adapter feature that is enabled. An enabled channel with
/// no factory here shows an error status instead of connecting.
pub fn factories() -> Vec<Arc<dyn ChannelFactory>> {
    [telegram()].into_iter().flatten().collect()
}

#[cfg(feature = "telegram")]
fn telegram() -> Option<Arc<dyn ChannelFactory>> {
    Some(Arc::new(sintra_channels::telegram::TelegramFactory))
}

#[cfg(not(feature = "telegram"))]
fn telegram() -> Option<Arc<dyn ChannelFactory>> {
    None
}
