//! The input streams of one connection: queues, refusals and dropped frames.

use sintra_shared::Locale;
use sintra_speech_protocol::{SpeechToCore, StreamId};
use std::collections::{HashMap, HashSet};
use tokio::sync::mpsc;

/// Refused stream ids remembered per connection, so the core hears about an
/// unknown stream once rather than once per 20 ms frame.
const REFUSED_MEMORY: usize = 1024;

/// Input for a stream's worker.
pub(super) enum Input {
    Audio(Vec<i16>),
    Locale(Locale),
}

/// The sending side of a stream's queue.
pub(super) struct StreamHandle {
    pub input: mpsc::Sender<Input>,
    pub dropped: u32,
}

/// The streams of one connection.
#[derive(Default)]
pub(super) struct Streams {
    pub live: HashMap<StreamId, StreamHandle>,
    /// Ids the core was already told are unknown.
    pub refused: HashSet<StreamId>,
}

impl Streams {
    /// Remembers a refused id; true the first time. The memory is cleared
    /// when full, at worst repeating one notice per id.
    pub fn refuse(&mut self, stream: StreamId) -> bool {
        if self.refused.len() >= REFUSED_MEMORY {
            self.refused.clear();
        }
        self.refused.insert(stream)
    }
}

/// Queues input for a stream. Returns a message for the core when the stream
/// is unknown (once per id) or frames had to be dropped.
pub(super) fn push(streams: &mut Streams, stream: StreamId, input: Input) -> Option<SpeechToCore> {
    let Some(handle) = streams.live.get_mut(&stream) else {
        return streams
            .refuse(stream)
            .then(|| error(Some(stream), "unknown stream".into()));
    };
    match handle.input.try_send(input) {
        Ok(()) if handle.dropped > 0 => Some(SpeechToCore::Dropped {
            stream,
            frames: std::mem::take(&mut handle.dropped),
        }),
        Ok(()) => None,
        Err(mpsc::error::TrySendError::Full(_)) => {
            handle.dropped += 1;
            None
        }
        Err(mpsc::error::TrySendError::Closed(_)) => {
            streams.live.remove(&stream);
            streams.refuse(stream);
            Some(error(Some(stream), "stream worker stopped".into()))
        }
    }
}

pub(super) fn error(stream: Option<StreamId>, message: String) -> SpeechToCore {
    SpeechToCore::Error {
        stream,
        id: None,
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::{Input, Streams, push};

    #[test]
    fn an_unknown_stream_is_reported_once() {
        let mut streams = Streams::default();
        assert!(push(&mut streams, 7, Input::Audio(vec![0; 320])).is_some());
        assert!(push(&mut streams, 7, Input::Audio(vec![0; 320])).is_none());
        assert!(push(&mut streams, 8, Input::Audio(vec![0; 320])).is_some());
    }
}
