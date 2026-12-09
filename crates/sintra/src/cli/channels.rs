//! Channel adapters compiled into this binary.

use sintra_channels::ChannelFactory;
use std::sync::Arc;

/// One factory per adapter feature that is enabled. An enabled channel with
/// no factory here shows an error status instead of connecting.
pub fn factories() -> Vec<Arc<dyn ChannelFactory>> {
    Vec::new()
}
