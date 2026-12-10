//! The final pass with a scripted recognizer.

use super::{FinalPass, Pending};
use crate::domain::final_recognizer::{FinalFailure, FinalRecognizer};
use sintra_config::CloudLanguage;
use sintra_shared::Locale;
use sintra_speech_protocol::{SpeechToCore, StreamId, TranscriptInfo};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};
use tokio::sync::mpsc;

/// Answers from a script, one entry per call, and counts the calls.
struct Scripted {
    answers: Mutex<Vec<Result<&'static str, FinalFailure>>>,
    calls: AtomicUsize,
    languages: Mutex<Vec<Option<Locale>>>,
}

impl Scripted {
    fn new(answers: Vec<Result<&'static str, FinalFailure>>) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self {
            answers: Mutex::new(answers),
            calls: AtomicUsize::new(0),
            languages: Mutex::default(),
        })
    }
}

#[async_trait::async_trait]
impl FinalRecognizer for Scripted {
    fn name(&self) -> &'static str {
        "scripted"
    }

    async fn recognize(&self, _: &[i16], language: Option<Locale>) -> Result<String, FinalFailure> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.languages.lock().unwrap().push(language);
        let answer = self.answers.lock().unwrap().remove(0);
        answer.map(str::to_owned)
    }
}

fn pending(stream: StreamId, local: &str) -> Pending {
    Pending {
        stream,
        locale: Locale::Ru,
        local: local.into(),
        info: TranscriptInfo {
            start_ms: 0,
            end_ms: 1000,
            decode_ms: 3,
            confidence: 1.0,
        },
        pcm: vec![0; 16_000],
        decided: Instant::now(),
    }
}

fn text(event: SpeechToCore) -> (StreamId, String) {
    match event {
        SpeechToCore::Final { stream, text, .. } => (stream, text),
        other => panic!("expected a final, got {other:?}"),
    }
}

#[tokio::test]
async fn cloud_text_replaces_the_local_final_in_order() {
    let recognizer = Scripted::new(vec![Ok("Синтра, привет."), Ok("Как дела?")]);
    let pass = FinalPass::new(
        recognizer.clone(),
        CloudLanguage::Locale,
        Duration::from_secs(1),
    );
    let (out, mut rx) = mpsc::channel(4);
    let queue = pass.queue(out);
    let mut direct = Vec::new();
    tokio::task::spawn_blocking(move || {
        queue.submit(pending(1, "синтра привет"), &mut |e| {
            direct.push(e)
        });
        queue.submit(pending(1, "как дела"), &mut |e| direct.push(e));
        assert!(direct.is_empty(), "both went through the queue");
    })
    .await
    .unwrap();
    assert_eq!(
        text(rx.recv().await.unwrap()),
        (1, "Синтра, привет.".into())
    );
    assert_eq!(text(rx.recv().await.unwrap()), (1, "Как дела?".into()));
    assert_eq!(*recognizer.languages.lock().unwrap(), [Some(Locale::Ru); 2]);
}

#[tokio::test]
async fn failures_give_the_local_final_and_open_the_breaker() {
    let recognizer = Scripted::new(vec![
        Err(FinalFailure::Unavailable("down".into())),
        Err(FinalFailure::Timeout),
    ]);
    let pass = FinalPass::new(
        recognizer.clone(),
        CloudLanguage::Multi,
        Duration::from_secs(1),
    );
    for _ in 0..3 {
        assert_eq!(
            pass.finish(&pending(2, "включи радио")).await,
            "включи радио"
        );
    }
    assert_eq!(
        recognizer.calls.load(Ordering::SeqCst),
        2,
        "the third utterance skips the open breaker"
    );
    assert_eq!(recognizer.languages.lock().unwrap()[0], None, "multi");
}
