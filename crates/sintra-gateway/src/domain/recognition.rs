//! The `/speech/recognition` response and request: who gives the final
//! transcripts and the NVIDIA key's state.

use serde::{Deserialize, Serialize};
use sintra_config::{CloudLanguage, FinalRecognizerKind, SecretSource};

/// Final-transcript settings as the dashboard sees them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RecognitionDto {
    /// `speech.final_recognizer`.
    pub final_recognizer: FinalRecognizerKind,
    /// `speech.nvidia.language`.
    pub language: CloudLanguage,
    /// `speech.nvidia.timeout_ms`, the default filled in.
    pub timeout_ms: u32,
    /// Where the audio goes when the cloud is on. Edited in the file only:
    /// the key is sent there.
    pub endpoint: String,
    /// Name of the key, so the dashboard can store it.
    pub key_name: &'static str,
    /// Where the key was found, or `None` when it is missing.
    pub key_source: Option<SecretSource>,
}

/// `PUT /speech/recognition`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecognitionRequest {
    /// Local or cloud finals.
    pub final_recognizer: FinalRecognizerKind,
    /// The language sent with each utterance.
    pub language: CloudLanguage,
    /// Time limit per utterance, in ms.
    pub timeout_ms: u32,
}
