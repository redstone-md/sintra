//! The expressive speech block of the system prompt for spoken replies.

use sintra_agent::PromptSection;
use sintra_config::ConfigStore;
use sintra_tools::ToolContext;
use sintra_voice::{SoundBank, expressive_guide};
use std::sync::Arc;

/// Teaches the agent the expressive tags on voice turns while
/// `[voice] expressive` is on; read each turn, so a change applies at once.
/// Text turns never get it, and their replies are stripped of tags anyway.
/// The sounds it lists are the soundpad's as they are on that turn.
pub struct ExpressivePrompt {
    config: Arc<ConfigStore>,
    sounds: Arc<SoundBank>,
}

impl ExpressivePrompt {
    /// The section over the live configuration and `sounds`.
    pub fn new(config: Arc<ConfigStore>, sounds: Arc<SoundBank>) -> Self {
        Self { config, sounds }
    }
}

impl PromptSection for ExpressivePrompt {
    fn section(&self, _ctx: &ToolContext) -> Option<String> {
        None
    }

    fn spoken_section(&self, _ctx: &ToolContext) -> Option<String> {
        let voice = &self.config.get().voice;
        let sounds = if voice.expressive_sounds {
            self.sounds.names()
        } else {
            Vec::new()
        };
        voice.expressive.then(|| expressive_guide(&sounds))
    }
}
