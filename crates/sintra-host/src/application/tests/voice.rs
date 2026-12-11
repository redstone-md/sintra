//! Voice turns: streamed to the room, and cut off by a listener.

use super::host::setup;
use super::message;
use sintra_agent::HistoryStore;
use sintra_channels::{Modality, ReplyStream, VoiceMeta};
use sintra_llm::Role;
use sintra_shared::Locale;
use std::sync::Mutex;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

/// Records what a voice room would speak; `interrupt` acts as a listener
/// talking over the reply after hearing `heard`.
pub(crate) struct FakeStream {
    cancel: CancellationToken,
    deltas: Mutex<Vec<String>>,
    pub(super) finished: Mutex<Option<String>>,
    heard: Mutex<Option<String>>,
}

impl FakeStream {
    pub(super) fn new(cancel: CancellationToken) -> Self {
        Self {
            cancel,
            deltas: Mutex::default(),
            finished: Mutex::default(),
            heard: Mutex::default(),
        }
    }

    fn interrupt(&self, heard: &str) {
        *self.heard.lock().unwrap() = Some(heard.to_owned());
        self.cancel.cancel();
    }
}

impl ReplyStream for FakeStream {
    fn delta(&self, text: &str) {
        self.deltas.lock().unwrap().push(text.to_owned());
    }

    fn finish(&self, reply: &str) {
        *self.finished.lock().unwrap() = Some(reply.to_owned());
    }

    fn heard(&self) -> Option<String> {
        self.heard.lock().unwrap().clone()
    }
}

pub(super) fn spoken(text: &str) -> sintra_channels::InboundEvent {
    let mut event = message("1", "room", text);
    event.modality = Modality::Voice;
    event.voice = Some(VoiceMeta {
        locale: Locale::Ru,
        addressed: true,
        room_size: 2,
        present: Vec::new(),
        earlier: Vec::new(),
    });
    event.reply_handle = Some("voice:room".into());
    event
}

#[tokio::test]
async fn a_voice_reply_streams_to_the_room_with_the_speaker_named() {
    let s = setup(false);
    s.host.handle(spoken("Привет")).await;
    let stream = s.channel.streams.lock().unwrap()[0].clone();
    // System prompt, voice prompt, who is in the room and the request.
    assert_eq!(*stream.deltas.lock().unwrap(), ["seen 4"]);
    assert_eq!(stream.finished.lock().unwrap().as_deref(), Some("seen 4"));
    assert!(s.channel.texts().is_empty(), "nothing is sent whole");
    let saved = s.history.history("telegram:room").await.unwrap();
    assert_eq!(saved[0].content, "[Alex] Привет");
}

/// Barge-in cancels the turn at once; the history keeps what was heard.
#[tokio::test]
async fn talking_over_a_voice_reply_cancels_the_turn_and_keeps_what_was_heard() {
    let s = setup(false);
    let host = s.host.clone();
    let turn = tokio::spawn(async move { host.handle(spoken("wait, tell a story")).await });
    let stream = loop {
        if let Some(stream) = s.channel.streams.lock().unwrap().first() {
            break stream.clone();
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    };
    stream.interrupt("Жил-был кот.");
    tokio::time::timeout(Duration::from_secs(2), turn)
        .await
        .expect("the cancelled turn ends at once")
        .unwrap();
    assert!(stream.finished.lock().unwrap().is_none());
    let saved = s.history.history("telegram:room").await.unwrap();
    assert_eq!(saved.len(), 2);
    assert_eq!(saved[1].role, Role::Assistant);
    assert_eq!(saved[1].content, "Жил-был кот. [interrupted]");
}

/// A fast command left no trace, so the model denied starting the music.
#[tokio::test]
async fn the_next_turn_sees_a_fast_command_sintra_ran() {
    use sintra_channels::InboundSink;
    let s = setup(false);
    s.host
        .answered(spoken("включи джаз"), "Ищу «джаз», сейчас включу.")
        .await;
    s.host.handle(spoken("зачем ты включила музыку")).await;
    let saved = s.history.history("telegram:room").await.unwrap();
    let texts: Vec<&str> = saved.iter().map(|m| m.content.as_str()).collect();
    assert_eq!(
        texts[..3],
        [
            "[Alex] включи джаз",
            "[quick command] Ищу «джаз», сейчас включу.",
            "[Alex] зачем ты включила музыку",
        ]
    );
}
