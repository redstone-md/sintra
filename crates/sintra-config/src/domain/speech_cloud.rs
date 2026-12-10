//! Cloud recognition of final transcripts: `[speech] final_recognizer` and
//! `[speech.nvidia]`. Off by default; when on, the audio of every finished
//! utterance leaves the machine (ADR 0009).

use serde::{Deserialize, Serialize};

/// Which recognizer gives the final transcript of an utterance. Partial
/// transcripts always come from the local streaming model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum FinalRecognizerKind {
    /// The local streaming model; no audio leaves the machine.
    #[default]
    Local,
    /// NVIDIA's hosted Whisper large-v3 (build.nvidia.com), with the local
    /// final as the fallback.
    Nvidia,
}

/// The language sent with an utterance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CloudLanguage {
    /// The stream's language (`ru` or `en`): faster and more accurate.
    #[default]
    Locale,
    /// Let Whisper detect it, for people who mix languages.
    Multi,
}

/// `[speech.nvidia]`: the hosted Riva endpoint and the Whisper model on it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct NvidiaSttConfig {
    /// gRPC endpoint [default: [`Self::DEFAULT_ENDPOINT`]]; `http://` for a
    /// self-hosted Riva or Whisper NIM in the LAN.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    /// NVCF function id of the model [default: [`Self::WHISPER_LARGE_V3`]].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function_id: Option<String>,
    /// Language sent with each utterance.
    #[serde(default)]
    pub language: CloudLanguage,
    /// Wait for the cloud final at most this long, in ms, before using the
    /// local one [default: [`Self::DEFAULT_TIMEOUT_MS`]].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_ms: Option<u32>,
}

impl NvidiaSttConfig {
    /// The variable or secrets-file entry holding the `nvapi-...` key.
    pub const KEY_NAME: &'static str = "NVIDIA_API_KEY";
    /// NVIDIA's hosted Riva gRPC endpoint.
    pub const DEFAULT_ENDPOINT: &'static str = "https://grpc.nvcf.nvidia.com:443";
    /// Function id of openai/whisper-large-v3 on build.nvidia.com.
    pub const WHISPER_LARGE_V3: &'static str = "b702f636-f60c-4a3d-a6f4-f3568c13bd7d";
    /// Default time limit per utterance, in ms.
    pub const DEFAULT_TIMEOUT_MS: u32 = 2500;
    /// Allowed [`Self::timeout_ms`].
    pub const TIMEOUTS_MS: std::ops::RangeInclusive<u32> = 300..=15_000;

    /// The endpoint to call.
    pub fn endpoint(&self) -> &str {
        self.endpoint.as_deref().unwrap_or(Self::DEFAULT_ENDPOINT)
    }

    /// The function id to route to; `None` for a self-hosted server, which
    /// needs none.
    pub fn function_id(&self) -> Option<&str> {
        match self.function_id.as_deref() {
            Some("") => None,
            Some(id) => Some(id),
            None if self.endpoint.is_none() => Some(Self::WHISPER_LARGE_V3),
            None => None,
        }
    }

    /// The time limit per utterance, in ms.
    pub fn timeout_ms(&self) -> u32 {
        self.timeout_ms.unwrap_or(Self::DEFAULT_TIMEOUT_MS)
    }

    /// True when nothing differs from the defaults, so a saved file omits it.
    pub fn is_default(&self) -> bool {
        *self == Self::default()
    }

    /// Checks the endpoint scheme, the function id and the timeout.
    pub fn validate(&self) -> Result<(), String> {
        let endpoint = self.endpoint();
        if !(endpoint.starts_with("https://") || endpoint.starts_with("http://")) {
            return Err("speech.nvidia.endpoint must start with https:// or http://".into());
        }
        let id_ok = |id: &str| id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if self.function_id.as_deref().is_some_and(|id| !id_ok(id)) {
            return Err("speech.nvidia.function_id may hold only letters, digits and -".into());
        }
        if !Self::TIMEOUTS_MS.contains(&self.timeout_ms()) {
            return Err("speech.nvidia.timeout_ms must be 300-15000".into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::NvidiaSttConfig;

    #[test]
    fn the_hosted_model_is_the_default_and_a_lan_server_needs_no_function_id() {
        let hosted = NvidiaSttConfig::default();
        assert_eq!(
            hosted.function_id(),
            Some(NvidiaSttConfig::WHISPER_LARGE_V3)
        );
        assert!(hosted.validate().is_ok());
        let lan = NvidiaSttConfig {
            endpoint: Some("http://192.168.1.20:50051".into()),
            ..NvidiaSttConfig::default()
        };
        assert_eq!(lan.function_id(), None);
        let bad = NvidiaSttConfig {
            endpoint: Some("grpc.nvcf.nvidia.com:443".into()),
            ..NvidiaSttConfig::default()
        };
        assert!(bad.validate().is_err());
    }
}
