//! The port for a recognizer that gives the final transcript of a finished
//! utterance from its whole audio, in place of the streaming model's.

use sintra_shared::Locale;

/// Why a final recognizer gave no text, by how long to leave it alone.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum FinalFailure {
    /// The key is missing or refused, or the settings cannot work.
    #[error("refused: {0}")]
    Refused(String),
    /// The service's rate limit was hit.
    #[error("rate limited: {0}")]
    RateLimited(String),
    /// No answer within the time limit.
    #[error("timed out")]
    Timeout,
    /// The service could not be reached or failed this request.
    #[error("unavailable: {0}")]
    Unavailable(String),
}

/// Recognizes a whole utterance once its turn has ended.
#[async_trait::async_trait]
pub trait FinalRecognizer: Send + Sync {
    /// Short name for log lines.
    fn name(&self) -> &'static str;

    /// The text of 16 kHz mono PCM; `language` is `None` to let the
    /// recognizer detect it. An empty string means nothing was heard.
    async fn recognize(
        &self,
        pcm: &[i16],
        language: Option<Locale>,
    ) -> Result<String, FinalFailure>;
}

/// Phrases Whisper is known to invent from noise and silence, taken from the
/// subtitles it was trained on. Lower case.
const HALLUCINATIONS: &[&str] = &[
    "продолжение следует",
    "субтитры",
    "редактор субтитров",
    "dimatorzok",
    "спасибо за просмотр",
    "thanks for watching",
    "thank you for watching",
    "subtitles by",
];

/// True when `cloud` holds one of those phrases and the local final does
/// not, so the cloud text is more likely invented than heard.
pub fn looks_invented(cloud: &str, local: &str) -> bool {
    let (cloud, local) = (cloud.to_lowercase(), local.to_lowercase());
    HALLUCINATIONS
        .iter()
        .any(|p| cloud.contains(p) && !local.contains(p))
}

#[cfg(test)]
mod tests {
    use super::looks_invented;

    #[test]
    fn subtitle_credits_are_dropped_unless_they_were_said() {
        assert!(looks_invented("Продолжение следует...", "да"));
        assert!(!looks_invented(
            "Продолжение следует.",
            "продолжение следует"
        ));
        assert!(!looks_invented(
            "Синтра, включи музыку.",
            "синтра включи музыку"
        ));
    }
}
