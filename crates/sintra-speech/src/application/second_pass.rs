//! The final transcript of an utterance: the second pass when it works, the
//! streaming recognizer's result otherwise.

use crate::application::final_pass::MAX_SECONDS;
use crate::domain::ports::{Recognition, Recognized, Transcriber};
use sintra_speech_protocol::SAMPLE_RATE;

/// Longest utterance kept for the second and final passes: 30 s of 16 kHz
/// audio, 1.9 MB. A longer turn keeps the streaming result rather than
/// holding more memory and blocking a decoder slot for seconds.
pub const MAX_SAMPLES: usize = (MAX_SECONDS * SAMPLE_RATE) as usize;

/// Audio of the current utterance, collected for the second pass.
#[derive(Debug, Default)]
pub struct UtteranceAudio {
    samples: Vec<f32>,
    overflowed: bool,
}

impl UtteranceAudio {
    /// Appends samples; past [`MAX_SAMPLES`] the buffer is dropped for good.
    pub fn push(&mut self, samples: &[f32]) {
        if self.overflowed {
            return;
        }
        if self.samples.len() + samples.len() > MAX_SAMPLES {
            self.overflowed = true;
            self.samples = Vec::new();
            return;
        }
        self.samples.extend_from_slice(samples);
    }

    /// The utterance, unless it was too long.
    pub fn samples(&self) -> Option<&[f32]> {
        (!self.overflowed).then_some(self.samples.as_slice())
    }
}

/// Words the streaming text needs for it to replace an empty second pass:
/// noise often gives one short streaming word that the second pass rightly
/// drops, while a real phrase the second pass lost has several.
const FALLBACK_WORDS: usize = 2;

/// Decodes the utterance with `second_pass` when there is one and the audio
/// was kept; on an error, or without either, flushes the streaming
/// recognition and returns its text. An empty second pass over a phrase the
/// streaming model heard as several words also falls back to that text.
pub fn final_result(
    second_pass: Option<(&dyn Transcriber, &UtteranceAudio)>,
    streaming: &mut dyn Recognition,
) -> Recognized {
    if let Some((transcriber, audio)) = second_pass
        && let Some(samples) = audio.samples()
    {
        match transcriber.transcribe(samples) {
            Ok(result) if !result.text.is_empty() => return result,
            Ok(result) => {
                let streaming = streaming.finish();
                let words = streaming.text.split_whitespace().count();
                return if words >= FALLBACK_WORDS {
                    streaming
                } else {
                    result
                };
            }
            Err(e) => tracing::warn!(error = %e, "second pass failed; using the streaming result"),
        }
    }
    streaming.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(Result<&'static str, &'static str>);

    impl Transcriber for Fixed {
        fn transcribe(&self, _: &[f32]) -> Result<Recognized, String> {
            self.0
                .map(|t| Recognized {
                    text: t.into(),
                    tokens: 2,
                })
                .map_err(Into::into)
        }
    }

    struct Streaming;

    impl Recognition for Streaming {
        fn accept(&mut self, _: &[f32]) {}
        fn partial(&mut self) -> Recognized {
            Recognized::default()
        }
        fn finish(&mut self) -> Recognized {
            Recognized {
                text: "тинтера включи джаз".into(),
                tokens: 3,
            }
        }
    }

    #[test]
    fn the_second_pass_wins_and_the_streaming_text_is_the_fallback() {
        let mut audio = UtteranceAudio::default();
        audio.push(&[0.0; 16_000]);
        let good = Fixed(Ok("синтра включи джаз"));
        let text = |pass: Option<(&dyn Transcriber, &UtteranceAudio)>| {
            final_result(pass, &mut Streaming).text
        };
        assert_eq!(text(Some((&good, &audio))), "синтра включи джаз");
        assert_eq!(
            text(Some((&Fixed(Err("onnx")), &audio))),
            "тинтера включи джаз"
        );
        assert_eq!(text(None), "тинтера включи джаз");
        // An empty second pass does not swallow a phrase the streaming model heard.
        assert_eq!(text(Some((&Fixed(Ok("")), &audio))), "тинтера включи джаз");
        // A turn longer than the buffer keeps the streaming result.
        audio.push(&vec![0.0; MAX_SAMPLES]);
        assert_eq!(text(Some((&good, &audio))), "тинтера включи джаз");
    }
}
