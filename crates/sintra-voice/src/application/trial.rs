//! A voice turn without Discord: audio in, transcript, routing decision and a
//! spoken reply out, through the same speech port and pipeline a voice room
//! uses. Backs `sintra voice-test`, so the local engine can be checked on the
//! Pi before a bot token exists.

use crate::application::audio::SpeakerPipeline;
use crate::application::audio::pipeline::INPUT_RATE;
use crate::application::router::{VoiceDecision, VoiceRouter};
use crate::domain::speech::{CoreToSpeech, ListenOptions, SpeechPort, SpeechToCore, next_id};
use crate::domain::voice_choice::VoiceStyle;
use sintra_shared::{DomainError, Locale};
use sintra_speech_protocol::TranscriptInfo;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::broadcast;

/// Discord's 20 ms packet: 960 samples per channel, two channels.
const PACKET: usize = 1920;
/// Silence after the utterance, longer than any end-of-turn setting.
const TAIL: Duration = Duration::from_millis(1500);
/// Longest wait for the final transcript or for synthesis to finish.
const ANSWER: Duration = Duration::from_secs(20);

/// What the engine heard and what the router made of it.
#[derive(Debug, Clone)]
pub struct Heard {
    /// The final transcript.
    pub text: String,
    /// The recognizer's language.
    pub locale: Locale,
    /// Engine timings and confidence.
    pub info: TranscriptInfo,
    /// Wall time from the last packet with speech to the transcript; it
    /// includes the end-of-turn silence the engine waits for.
    pub latency: Duration,
    /// Partial transcripts seen on the way.
    pub partials: usize,
    /// The routing decision for the transcript.
    pub decision: VoiceDecision,
}

/// Synthesized reply audio.
#[derive(Debug, Clone)]
pub struct Spoken {
    /// Mono PCM.
    pub pcm: Vec<i16>,
    /// Sample rate of `pcm`.
    pub sample_rate: u32,
    /// Wall time to the first chunk: what a listener waits for.
    pub first_audio: Duration,
    /// Wall time to the last chunk.
    pub total: Duration,
}

impl Spoken {
    /// Length of the audio.
    pub fn duration(&self) -> Duration {
        Duration::from_secs_f64(self.pcm.len() as f64 / f64::from(self.sample_rate.max(1)))
    }
}

/// Runs voice turns against a speech engine.
pub struct VoiceTrial {
    speech: Arc<dyn SpeechPort>,
    router: VoiceRouter,
    /// Time per 20 ms packet; 20 ms is real time, as Discord delivers it.
    pace: Duration,
}

impl VoiceTrial {
    /// A trial over a speech port and the configured router, fed in real time.
    pub fn new(speech: Arc<dyn SpeechPort>, router: VoiceRouter) -> Self {
        Self {
            speech,
            router,
            pace: Duration::from_millis(20),
        }
    }

    /// Feeds packets faster than real time; the engine queues about 2 s per
    /// stream, so moderate speed-ups still test the real path.
    pub fn with_pace(mut self, pace: Duration) -> Self {
        self.pace = pace;
        self
    }

    /// Streams 48 kHz interleaved stereo, as Discord decodes it, through the
    /// speaker pipeline and returns the final transcript with its decision,
    /// or `None` when the engine heard no speech.
    pub async fn listen(
        &self,
        stereo: &[i16],
        locale: Option<Locale>,
    ) -> Result<Option<Heard>, DomainError> {
        let stream = next_id();
        let mut events = self.speech.subscribe();
        let listen = ListenOptions {
            wake_word: false,
            transcribe: true,
        };
        self.speech
            .send(CoreToSpeech::Open {
                stream,
                locale,
                listen,
            })
            .await?;
        let silence = vec![0i16; INPUT_RATE * 2 * TAIL.as_millis() as usize / 1000];
        let packets = (stereo.len() + silence.len()).div_ceil(PACKET) as u32;
        // Events are read while audio is still fed, so the transcript's
        // arrival time is measured, not the end of the feeding.
        let feed = async {
            let mut pipeline = SpeakerPipeline::new()?;
            let mut tick = tokio::time::interval(self.pace);
            let mut last_audio = Instant::now();
            for (n, packet) in stereo
                .chunks(PACKET)
                .chain(silence.chunks(PACKET))
                .enumerate()
            {
                tick.tick().await;
                for pcm in pipeline.push(packet) {
                    self.speech
                        .send(CoreToSpeech::Audio { stream, pcm })
                        .await?;
                }
                if n * PACKET < stereo.len() {
                    last_audio = Instant::now();
                }
            }
            Ok::<_, DomainError>(last_audio)
        };
        let wait = self.final_for(stream, &mut events, self.pace * packets + ANSWER);
        let (fed, heard) = tokio::join!(feed, wait);
        let last_audio = fed?;
        self.speech.send(CoreToSpeech::Close { stream }).await?;
        Ok(heard?.map(|(mut heard, arrived)| {
            heard.latency = arrived.saturating_duration_since(last_audio);
            heard
        }))
    }

    async fn final_for(
        &self,
        stream: u64,
        events: &mut broadcast::Receiver<SpeechToCore>,
        within: Duration,
    ) -> Result<Option<(Heard, Instant)>, DomainError> {
        let mut partials = 0;
        let deadline = tokio::time::Instant::now() + within;
        loop {
            let event = match tokio::time::timeout_at(deadline, events.recv()).await {
                Ok(Ok(event)) => event,
                Ok(Err(broadcast::error::RecvError::Lagged(_))) => continue,
                Ok(Err(broadcast::error::RecvError::Closed)) | Err(_) => return Ok(None),
            };
            match event {
                SpeechToCore::Partial { stream: s, .. } if s == stream => partials += 1,
                SpeechToCore::Final {
                    stream: s,
                    text,
                    locale,
                    info,
                } if s == stream => {
                    let decision = self.router.decide(&text, false);
                    let heard = Heard {
                        text,
                        locale,
                        info,
                        latency: Duration::ZERO,
                        partials,
                        decision,
                    };
                    return Ok(Some((heard, Instant::now())));
                }
                SpeechToCore::Error {
                    stream: Some(s),
                    message,
                    ..
                } if s == stream => return Err(DomainError::unavailable(message)),
                SpeechToCore::Dropped { stream: s, frames } if s == stream => {
                    tracing::warn!(
                        frames,
                        "the engine dropped audio; it is slower than real time"
                    );
                }
                _ => {}
            }
        }
    }

    /// Synthesizes `text` in the configured voice and collects the audio.
    pub async fn speak(&self, text: &str, locale: Locale) -> Result<Spoken, DomainError> {
        self.speak_as(text, locale, &VoiceStyle::default()).await
    }

    /// Synthesizes `text` in `style` and collects the audio.
    pub async fn speak_as(
        &self,
        text: &str,
        locale: Locale,
        style: &VoiceStyle,
    ) -> Result<Spoken, DomainError> {
        let id = next_id();
        let mut events = self.speech.subscribe();
        let started = Instant::now();
        self.speech
            .send(CoreToSpeech::Synthesize {
                id,
                locale,
                text: text.to_owned(),
                voice: style.voice.clone(),
                speed: style.speed,
            })
            .await?;
        let mut spoken = Spoken {
            pcm: Vec::new(),
            sample_rate: 0,
            first_audio: Duration::ZERO,
            total: Duration::ZERO,
        };
        let deadline = tokio::time::Instant::now() + ANSWER;
        loop {
            let event = match tokio::time::timeout_at(deadline, events.recv()).await {
                Ok(Ok(event)) => event,
                Ok(Err(broadcast::error::RecvError::Lagged(_))) => {
                    return Err(DomainError::unavailable("lost synthesized audio"));
                }
                Ok(Err(broadcast::error::RecvError::Closed)) | Err(_) => {
                    return Err(DomainError::unavailable("no synthesized audio in time"));
                }
            };
            match event {
                SpeechToCore::Speech {
                    id: got,
                    pcm,
                    sample_rate,
                    last,
                } if got == id => {
                    if spoken.pcm.is_empty() && !pcm.is_empty() {
                        spoken.first_audio = started.elapsed();
                    }
                    spoken.pcm.extend(pcm);
                    spoken.sample_rate = sample_rate.max(spoken.sample_rate);
                    if last {
                        spoken.total = started.elapsed();
                        return Ok(spoken);
                    }
                }
                SpeechToCore::Error {
                    id: Some(got),
                    message,
                    ..
                } if got == id => return Err(DomainError::unavailable(message)),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
#[path = "trial_tests.rs"]
mod tests;
