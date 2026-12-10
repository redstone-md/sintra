use super::*;
use crate::application::voice_bank::VoiceBank;
use crate::domain::ports::{Recognizer, VoiceDetector, VoiceDetectorFactory};
use std::collections::HashMap;

/// Speech is any frame louder than a threshold; no hangover.
struct LoudVad(bool);

impl VoiceDetector for LoudVad {
    fn accept(&mut self, samples: &[f32]) {
        self.0 = samples.iter().any(|s| s.abs() > 0.1);
    }
    fn is_speech(&self) -> bool {
        self.0
    }
}

struct LoudVadFactory;

impl VoiceDetectorFactory for LoudVadFactory {
    fn create(&self) -> Result<Box<dyn VoiceDetector>, String> {
        Ok(Box::new(LoudVad(false)))
    }
}

/// "Recognizes" one word per 100 ms of audio it was given.
struct CountingRecognizer(&'static str);

struct Counting(&'static str, usize);

impl Recognizer for CountingRecognizer {
    fn start(&self) -> Box<dyn Recognition> {
        Box::new(Counting(self.0, 0))
    }
}

impl Recognition for Counting {
    fn accept(&mut self, samples: &[f32]) {
        self.1 += samples.len();
    }
    fn partial(&mut self) -> Recognized {
        let words = self.1 / 1600;
        Recognized {
            text: vec![self.0; words].join(" "),
            tokens: words,
        }
    }
    fn finish(&mut self) -> Recognized {
        self.partial()
    }
}

fn engines() -> Arc<Engines> {
    let mut stt: HashMap<Locale, Arc<dyn Recognizer>> = HashMap::new();
    stt.insert(Locale::Ru, Arc::new(CountingRecognizer("да")));
    stt.insert(Locale::En, Arc::new(CountingRecognizer("yes")));
    Arc::new(Engines {
        vad: Arc::new(LoudVadFactory),
        stt,
        second_pass: HashMap::new(),
        tts: VoiceBank::none(Locale::Ru),
        default_locale: Locale::Ru,
        max_streams: 4,
    })
}

fn run(listener: &mut Listener, frames: usize, level: i16) -> Vec<SpeechToCore> {
    let mut events = Vec::new();
    for _ in 0..frames {
        listener.push(&[level; 320], &mut |e| events.push(e));
    }
    events
}

#[test]
fn a_turn_yields_activity_partials_and_a_final_with_preroll() {
    let mut listener = Listener::new(3, engines(), None, true).unwrap();
    assert!(run(&mut listener, 75, 0).is_empty(), "silence is quiet");
    let speech = run(&mut listener, 50, 8000);
    assert_eq!(
        speech[0],
        SpeechToCore::Activity {
            stream: 3,
            speaking: true
        }
    );
    assert!(
        speech
            .iter()
            .any(|e| matches!(e, SpeechToCore::Partial { .. }))
    );
    let end = run(&mut listener, 1, 0);
    let SpeechToCore::Final {
        text, locale, info, ..
    } = &end[1]
    else {
        panic!("expected a final transcript, got {end:?}");
    };
    assert_eq!(*locale, Locale::Ru);
    // 1000 ms pre-roll, 1000 ms speech and the 20 ms frame that ended it.
    assert_eq!(text.split(' ').count(), 20);
    assert_eq!((info.start_ms, info.end_ms), (500, 2500));
}

#[test]
fn a_locale_switch_applies_to_the_next_turn_and_unknown_ones_fall_back() {
    let mut listener = Listener::new(1, engines(), Some(Locale::En), true).unwrap();
    run(&mut listener, 10, 8000);
    listener.set_locale(Locale::Ru);
    let end = run(&mut listener, 1, 0);
    assert!(
        matches!(
            &end[1],
            SpeechToCore::Final {
                locale: Locale::En,
                ..
            }
        ),
        "the running turn keeps its language"
    );
    run(&mut listener, 10, 8000);
    let mut closing = Vec::new();
    listener.finish(&mut |e| closing.push(e));
    assert!(matches!(
        &closing[1],
        SpeechToCore::Final {
            locale: Locale::Ru,
            ..
        }
    ));
}

#[test]
fn without_transcription_only_activity_is_reported() {
    let mut listener = Listener::new(2, engines(), None, false).unwrap();
    let mut events = run(&mut listener, 20, 8000);
    events.extend(run(&mut listener, 2, 0));
    assert_eq!(events.len(), 2);
}
