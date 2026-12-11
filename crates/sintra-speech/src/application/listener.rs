//! One input stream: VAD gates a streaming recognizer.
//!
//! The recognizer runs only while the VAD hears speech, so a silent Discord
//! member costs one small Silero run per 32 ms and no transducer work. Silero
//! confirms speech a few hundred milliseconds after it starts, so the stream
//! keeps a short pre-roll of audio and feeds it to the recognizer at onset,
//! which keeps the first syllable in the transcript.
//!
//! The utterance's audio is kept when the language has a local second-pass
//! model or a final pass is configured. The second pass decodes it when the
//! turn ends; the final pass (see `final_pass`) then gets the audio with that
//! text as its fallback and emits the `Final`.

use crate::application::engines::Engines;
use crate::application::final_pass::{FinalQueue, Pending};
use crate::application::second_pass::{UtteranceAudio, final_result};
use crate::application::stats;
use crate::domain::endpoint::{self, HOLD_MS};
use crate::domain::gain::GainControl;
use crate::domain::pcm::{samples_to_ms, to_f32, to_i16};
use crate::domain::ports::{Recognition, Recognized, VoiceDetector};
use sintra_shared::Locale;
use sintra_speech_protocol::{SAMPLE_RATE, SpeechToCore, StreamId, TranscriptInfo};
use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Instant;

/// Audio kept before the VAD's onset decision: its minimum speech duration
/// (250 ms), the 32 ms window, and margin for a soft first syllable that
/// Silero scores below its threshold.
const PREROLL_SAMPLES: usize = SAMPLE_RATE as usize;
/// The hold after a continuation word, in samples.
const HOLD_SAMPLES: usize = (SAMPLE_RATE * HOLD_MS / 1000) as usize;

/// An utterance being recognized.
struct Utterance {
    recognition: Box<dyn Recognition>,
    audio: Option<UtteranceAudio>,
    locale: Locale,
    start_sample: u64,
    last_partial: String,
}

impl Utterance {
    fn accept(&mut self, samples: &[f32]) {
        self.recognition.accept(samples);
        if let Some(audio) = self.audio.as_mut() {
            audio.push(samples);
        }
    }
}

/// The listening state of one stream.
pub struct Listener {
    stream: StreamId,
    engines: Arc<Engines>,
    vad: Box<dyn VoiceDetector>,
    gain: GainControl,
    transcribe: bool,
    locale: Locale,
    preroll: VecDeque<f32>,
    current: Option<Utterance>,
    speaking: bool,
    /// Samples a turn is still held open after the VAD went quiet.
    hold: Option<usize>,
    position: u64,
    final_queue: Option<FinalQueue>,
}

impl Listener {
    /// A listener for `stream` in `locale` (or the default language).
    pub fn new(
        stream: StreamId,
        engines: Arc<Engines>,
        locale: Option<Locale>,
        transcribe: bool,
    ) -> Result<Self, String> {
        let vad = engines.vad.create()?;
        let locale = engines.pick(locale);
        Ok(Self {
            stream,
            engines,
            vad,
            gain: GainControl::default(),
            transcribe,
            locale,
            preroll: VecDeque::with_capacity(PREROLL_SAMPLES),
            current: None,
            speaking: false,
            hold: None,
            position: 0,
            final_queue: None,
        })
    }

    /// Hands finished utterances to a final pass instead of emitting the
    /// local final.
    pub fn with_final_queue(mut self, queue: Option<FinalQueue>) -> Self {
        self.final_queue = queue;
        self
    }

    /// Switches the language from the next utterance on.
    pub fn set_locale(&mut self, locale: Locale) {
        self.locale = self.engines.pick(Some(locale));
    }

    /// Feeds one frame and reports events through `emit`.
    pub fn push(&mut self, pcm: &[i16], emit: &mut dyn FnMut(SpeechToCore)) {
        let started = Instant::now();
        let mut samples = to_f32(pcm);
        self.gain.apply(&mut samples);
        self.vad.accept(&samples);
        let speaking = self.still_speaking(samples.len());
        let was_speaking = std::mem::replace(&mut self.speaking, speaking);
        match (was_speaking, speaking) {
            (false, true) => self.begin(&samples, emit),
            (true, true) => self.listen(&samples, emit),
            (true, false) => {
                if let Some(u) = self.current.as_mut() {
                    u.accept(&samples);
                }
                self.end(emit);
            }
            (false, false) => {}
        }
        self.preroll.extend(samples.iter().copied());
        let excess = self.preroll.len().saturating_sub(PREROLL_SAMPLES);
        self.preroll.drain(..excess);
        // The turn just ended took this audio; the next turn's pre-roll must
        // not repeat it, or its last word opens the next transcript.
        if was_speaking && !speaking {
            self.preroll.clear();
        }
        self.position += samples.len() as u64;
        stats::busy("listen", started.elapsed());
    }

    /// Whether the turn goes on: the VAD hears speech, or it just went quiet
    /// after a word that rarely ends a phrase and the hold has time left.
    fn still_speaking(&mut self, samples: usize) -> bool {
        if self.vad.is_speech() {
            self.hold = None;
            return true;
        }
        if !self.speaking {
            return false;
        }
        let left = match self.hold {
            Some(left) => left,
            None if self
                .current
                .as_ref()
                .is_some_and(|u| endpoint::continues(&u.last_partial)) =>
            {
                HOLD_SAMPLES
            }
            None => return false,
        };
        self.hold = left.checked_sub(samples).filter(|l| *l > 0);
        self.hold.is_some()
    }

    /// Finishes a turn in progress, for a closing stream.
    pub fn finish(&mut self, emit: &mut dyn FnMut(SpeechToCore)) {
        if std::mem::take(&mut self.speaking) {
            self.end(emit);
        }
    }

    fn begin(&mut self, samples: &[f32], emit: &mut dyn FnMut(SpeechToCore)) {
        emit(SpeechToCore::Activity {
            stream: self.stream,
            speaking: true,
        });
        let Some(recognizer) = self.engines.stt.get(&self.locale).cloned() else {
            return;
        };
        if !self.transcribe {
            return;
        }
        let preroll: Vec<f32> = self.preroll.iter().copied().collect();
        let mut utterance = Utterance {
            recognition: recognizer.start(),
            audio: (self.final_queue.is_some()
                || self.engines.second_pass.contains_key(&self.locale))
            .then(UtteranceAudio::default),
            locale: self.locale,
            start_sample: self.position - preroll.len() as u64,
            last_partial: String::new(),
        };
        utterance.accept(&preroll);
        utterance.accept(samples);
        self.current = Some(utterance);
    }

    fn listen(&mut self, samples: &[f32], emit: &mut dyn FnMut(SpeechToCore)) {
        let Some(u) = self.current.as_mut() else {
            return;
        };
        u.accept(samples);
        let partial = u.recognition.partial();
        if !partial.text.is_empty() && partial.text != u.last_partial {
            u.last_partial.clone_from(&partial.text);
            emit(SpeechToCore::Partial {
                stream: self.stream,
                text: partial.text,
            });
        }
    }

    fn end(&mut self, emit: &mut dyn FnMut(SpeechToCore)) {
        let utterance = self.current.take();
        emit(SpeechToCore::Activity {
            stream: self.stream,
            speaking: false,
        });
        let Some(mut u) = utterance else {
            return;
        };
        let decided = Instant::now();
        let second_pass = self.engines.second_pass.get(&u.locale);
        let pass = second_pass
            .zip(u.audio.as_ref())
            .map(|(t, a)| (t.as_ref(), a));
        let second = pass.is_some();
        let result = final_result(pass, u.recognition.as_mut());
        stats::busy("final", decided.elapsed());
        stats::final_ms(if second { "second" } else { "local" }, decided.elapsed());
        let decode_ms = decided.elapsed().as_millis().min(u128::from(u32::MAX)) as u32;
        if result.text.is_empty() {
            return;
        }
        let start_ms = samples_to_ms(u.start_sample, SAMPLE_RATE);
        let end_ms = samples_to_ms(self.position, SAMPLE_RATE);
        let info = TranscriptInfo {
            start_ms,
            end_ms,
            decode_ms,
            confidence: confidence(&result, end_ms.saturating_sub(start_ms)),
        };
        // The final pass hook: the whole utterance goes to the final
        // recognizer, which emits the `Final` with the local text as fallback.
        let audio = u.audio.as_ref().and_then(UtteranceAudio::samples);
        if let (Some(queue), Some(audio)) = (&self.final_queue, audio) {
            let pending = Pending {
                stream: self.stream,
                locale: u.locale,
                local: result.text,
                info,
                pcm: to_i16(audio),
                decided,
            };
            queue.submit(pending, emit);
            return;
        }
        emit(SpeechToCore::Final {
            stream: self.stream,
            info,
            text: result.text,
            locale: u.locale,
        });
    }
}

/// A rough confidence from the token rate: noise and the wrong language tend
/// to give few tokens for a long stretch of "speech". Three or more tokens per
/// second, the low end of normal speech for these BPE vocabularies, scores 1.
fn confidence(result: &Recognized, duration_ms: u64) -> f32 {
    if result.tokens == 0 || duration_ms == 0 {
        return 0.0;
    }
    let rate = result.tokens as f32 / (duration_ms as f32 / 1000.0);
    (rate / 3.0).clamp(0.0, 1.0)
}

#[cfg(test)]
#[path = "listener_tests.rs"]
mod tests;
