//! `/speech/recognition` use cases: turning cloud final transcripts on or
//! off. The engine reads the setting at its next start.

use crate::application::config::save_error;
use crate::domain::error::GatewayError;
use crate::domain::recognition::{RecognitionDto, RecognitionRequest};
use sintra_config::{ConfigStore, NvidiaSttConfig, SecretStore};
use std::sync::Arc;

/// Final-transcript settings for the dashboard.
pub struct RecognitionService {
    store: Arc<ConfigStore>,
    secrets: Arc<SecretStore>,
}

impl RecognitionService {
    /// A service over the live configuration and the key store.
    pub fn new(store: Arc<ConfigStore>, secrets: Arc<SecretStore>) -> Self {
        Self { store, secrets }
    }

    /// The current settings and whether the key is set.
    pub fn view(&self) -> RecognitionDto {
        let config = self.store.get();
        let nvidia = &config.speech.nvidia;
        RecognitionDto {
            final_recognizer: config.speech.final_recognizer,
            language: nvidia.language,
            timeout_ms: nvidia.timeout_ms(),
            endpoint: nvidia.endpoint().to_owned(),
            key_name: NvidiaSttConfig::KEY_NAME,
            key_source: self.secrets.source(NvidiaSttConfig::KEY_NAME),
        }
    }

    /// Saves the choice; the endpoint and function id stay as the file has them.
    pub fn update(&self, request: RecognitionRequest) -> Result<RecognitionDto, GatewayError> {
        let mut config = (*self.store.get()).clone();
        config.speech.final_recognizer = request.final_recognizer;
        let nvidia = &mut config.speech.nvidia;
        nvidia.language = request.language;
        // The default stays unset in the file, so a later default applies.
        nvidia.timeout_ms = (request.timeout_ms != NvidiaSttConfig::DEFAULT_TIMEOUT_MS)
            .then_some(request.timeout_ms);
        self.store.replace(config).map_err(save_error)?;
        Ok(self.view())
    }
}
