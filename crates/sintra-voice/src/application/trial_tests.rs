//! Tests of the voice trial against a scripted engine.

use super::VoiceTrial;
use crate::application::router::{VoiceDecision, VoiceRouter};
use crate::domain::intent::FastIntent;
use crate::domain::speech::{CoreToSpeech, SpeechPort, SpeechToCore};
use crate::{Addressing, FastPath, ListenModes};
use async_trait::async_trait;
use sintra_shared::{DomainError, Locale};
use sintra_speech_protocol::TranscriptInfo;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;
use tokio::sync::broadcast;

/// Hears "синтра включи джаз" after one second of 16 kHz frames.
struct Scripted {
    events: broadcast::Sender<SpeechToCore>,
    frames: AtomicUsize,
}

#[async_trait]
impl SpeechPort for Scripted {
    async fn send(&self, message: CoreToSpeech) -> Result<(), DomainError> {
        if let CoreToSpeech::Audio { stream, pcm } = message {
            assert_eq!(pcm.len(), 320);
            if self.frames.fetch_add(1, Ordering::SeqCst) + 1 == 50 {
                let _ = self.events.send(SpeechToCore::Final {
                    stream,
                    text: "синтра включи джаз".into(),
                    locale: Locale::Ru,
                    info: TranscriptInfo {
                        start_ms: 0,
                        end_ms: 1000,
                        decode_ms: 30,
                        confidence: 0.8,
                    },
                });
            }
        }
        Ok(())
    }

    fn subscribe(&self) -> broadcast::Receiver<SpeechToCore> {
        self.events.subscribe()
    }
}

#[tokio::test]
async fn discord_audio_is_framed_heard_and_routed() {
    let speech = Arc::new(Scripted {
        events: broadcast::channel(64).0,
        frames: AtomicUsize::new(0),
    });
    let router = VoiceRouter::new(
        Addressing::default(),
        FastPath::default(),
        ListenModes::default(),
    );
    let trial = VoiceTrial::new(speech.clone(), router).with_pace(Duration::from_micros(100));
    // One second of 48 kHz stereo.
    let heard = trial
        .listen(&vec![100; 96_000], None)
        .await
        .unwrap()
        .unwrap();
    assert!(matches!(
        heard.decision,
        VoiceDecision::Fast(FastIntent::Play(_))
    ));
    // One second of speech and the 1.5 s tail, as 20 ms frames.
    assert_eq!(speech.frames.load(Ordering::SeqCst), 125);
}
