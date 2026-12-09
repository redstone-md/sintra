//! Where the host gets the LLM chain for a turn.

use sintra_llm::{LiveChain, ProviderChain};
use std::sync::Arc;

/// The chain in force now. A port so tests can pass a scripted chain.
pub trait ChainSource: Send + Sync {
    /// The chain for the next turn.
    fn current(&self) -> Arc<ProviderChain>;
}

impl ChainSource for LiveChain {
    fn current(&self) -> Arc<ProviderChain> {
        LiveChain::current(self)
    }
}
