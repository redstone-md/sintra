//! How the channel supervisor builds adapters it has to start.

use crate::domain::channel::Channel;
use sintra_shared::DomainError;
use std::sync::Arc;

/// Settings an adapter needs besides its token.
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct ChannelSettings {
    /// Spellings of the assistant's name (`voice.names`); empty means the
    /// built-in ones. In groups a message addressed by name is answered.
    pub names: Vec<String>,
}

/// Builds one kind of adapter. Each compiled-in adapter registers one factory
/// with the supervisor; channels without a factory report an error status.
pub trait ChannelFactory: Send + Sync {
    /// Channel id it builds, such as `telegram`; matches `[channels.<id>]`.
    fn id(&self) -> &'static str;

    /// Builds a stopped adapter. `token` is secret: never log it or put it in
    /// an error message.
    fn create(
        &self,
        token: &str,
        settings: &ChannelSettings,
    ) -> Result<Arc<dyn Channel>, DomainError>;
}
