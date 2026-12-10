//! NVIDIA's hosted Whisper large-v3 as the final recognizer, through the
//! Riva gRPC API on build.nvidia.com (ADR 0009).

use crate::application::final_pass::FinalPass;
use crate::domain::final_recognizer::{FinalFailure, FinalRecognizer};
use sintra_config::{FinalRecognizerKind, NvidiaSttConfig, SecretStore, SpeechConfig};
use sintra_riva::{RivaAsr, RivaConfig, RivaError};
use sintra_shared::Locale;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// Whisper behind a Riva endpoint.
pub struct NvidiaWhisper {
    asr: RivaAsr,
}

impl NvidiaWhisper {
    /// A client for `[speech.nvidia]` with `api_key`; nothing is sent yet.
    pub fn new(config: &NvidiaSttConfig, api_key: Option<String>) -> Result<Self, RivaError> {
        let asr = RivaAsr::new(RivaConfig {
            endpoint: config.endpoint().to_owned(),
            function_id: config.function_id().map(str::to_owned),
            api_key: api_key.map(Into::into),
            timeout: Duration::from_millis(u64::from(config.timeout_ms())),
        })?;
        Ok(Self { asr })
    }
}

#[async_trait::async_trait]
impl FinalRecognizer for NvidiaWhisper {
    fn name(&self) -> &'static str {
        "nvidia-whisper"
    }

    async fn recognize(
        &self,
        pcm: &[i16],
        language: Option<Locale>,
    ) -> Result<String, FinalFailure> {
        let code = match language {
            Some(Locale::Ru) => "ru",
            Some(Locale::En) => "en",
            None => "multi",
        };
        let transcript = self.asr.recognize(pcm, code).await.map_err(failure)?;
        Ok(transcript.text)
    }
}

fn failure(error: RivaError) -> FinalFailure {
    match error {
        RivaError::Config(m) | RivaError::Unauthorized(m) => FinalFailure::Refused(m),
        RivaError::RateLimited(m) => FinalFailure::RateLimited(m),
        RivaError::Timeout => FinalFailure::Timeout,
        RivaError::Unavailable(m) => FinalFailure::Unavailable(m),
        error @ RivaError::Failed { .. } => FinalFailure::Unavailable(error.to_string()),
    }
}

/// The final pass `[speech]` asks for, or `None` for local finals. A
/// missing key for the hosted API is a warning, not an error: the engine
/// still serves with local finals.
pub fn final_pass(
    speech: &SpeechConfig,
    config_path: &Path,
) -> anyhow::Result<Option<Arc<FinalPass>>> {
    if speech.final_recognizer == FinalRecognizerKind::Local {
        return Ok(None);
    }
    let config = &speech.nvidia;
    let key = match SecretStore::load(&SecretStore::beside(config_path)) {
        Ok(store) => store.get(NvidiaSttConfig::KEY_NAME),
        Err(error) => {
            tracing::warn!(%error, "cannot read the secrets file");
            None
        }
    };
    if key.is_none() && config.function_id().is_some() {
        tracing::warn!(
            "speech.final_recognizer is nvidia but {} is not set; final transcripts stay local",
            NvidiaSttConfig::KEY_NAME
        );
        return Ok(None);
    }
    let whisper = NvidiaWhisper::new(config, key)?;
    tracing::info!(
        endpoint = config.endpoint(),
        language = ?config.language,
        timeout_ms = config.timeout_ms(),
        "final transcripts from NVIDIA Whisper; utterance audio is sent to that endpoint"
    );
    Ok(Some(FinalPass::new(
        Arc::new(whisper),
        config.language,
        Duration::from_millis(u64::from(config.timeout_ms())),
    )))
}
