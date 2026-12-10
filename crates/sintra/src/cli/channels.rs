//! Channel adapters compiled into this binary.

use sintra_channels::ChannelFactory;
use std::sync::Arc;

/// One factory per adapter feature that is enabled. An enabled channel with
/// no factory here shows an error status instead of connecting. Discord
/// adapters join voice channels through `voice` when it is set.
pub fn factories(voice: Option<VoiceHub>) -> Vec<Arc<dyn ChannelFactory>> {
    [telegram(), discord(voice)].into_iter().flatten().collect()
}

#[cfg(feature = "telegram")]
fn telegram() -> Option<Arc<dyn ChannelFactory>> {
    Some(Arc::new(
        sintra_channels::telegram::TelegramFactory::default(),
    ))
}

#[cfg(not(feature = "telegram"))]
fn telegram() -> Option<Arc<dyn ChannelFactory>> {
    None
}

#[cfg(feature = "discord")]
fn discord(voice: Option<VoiceHub>) -> Option<Arc<dyn ChannelFactory>> {
    use sintra_channels::discord::DiscordFactory;
    Some(Arc::new(match voice {
        Some(hub) => DiscordFactory::with_voice(hub),
        None => DiscordFactory::text_only(),
    }))
}

#[cfg(not(feature = "discord"))]
fn discord(_voice: Option<VoiceHub>) -> Option<Arc<dyn ChannelFactory>> {
    None
}

/// The voice hub type, or a placeholder when Discord is not compiled in.
#[cfg(feature = "discord")]
pub type VoiceHub = sintra_channels::discord::VoiceHub;
/// The voice hub type, or a placeholder when Discord is not compiled in.
#[cfg(not(feature = "discord"))]
pub type VoiceHub = std::convert::Infallible;
