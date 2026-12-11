//! Newline-delimited JSON streams: one JSON object per line, empty lines
//! as keep-alives.

use crate::domain::error::LichessError;
use futures_util::{Stream, StreamExt};
use serde::de::DeserializeOwned;
use std::pin::Pin;

/// Longest line read; a game's full state is a few kilobytes.
const MAX_LINE: usize = 1 << 20;

type Chunks = Pin<Box<dyn Stream<Item = Result<Vec<u8>, String>> + Send>>;

/// Lines of an NDJSON response body.
pub struct Ndjson {
    chunks: Chunks,
    buffer: Vec<u8>,
}

impl std::fmt::Debug for Ndjson {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ndjson").finish_non_exhaustive()
    }
}

impl Ndjson {
    /// Reads the body of `response` line by line.
    pub fn new(response: reqwest::Response) -> Self {
        let chunks = response
            .bytes_stream()
            .map(|chunk| chunk.map(|b| b.to_vec()).map_err(|e| e.to_string()));
        Self {
            chunks: Box::pin(chunks),
            buffer: Vec::new(),
        }
    }

    /// The next object; `None` when the stream ends. A line that is not a
    /// `T` is skipped, so new event types do not break the stream.
    pub async fn next<T: DeserializeOwned>(&mut self) -> Option<Result<T, LichessError>> {
        loop {
            while let Some(end) = self.buffer.iter().position(|&b| b == b'\n') {
                let line: Vec<u8> = self.buffer.drain(..=end).collect();
                let line = line.trim_ascii();
                if line.is_empty() {
                    continue;
                }
                match serde_json::from_slice(line) {
                    Ok(value) => return Some(Ok(value)),
                    Err(error) => tracing::debug!(%error, "skipped an unreadable Lichess line"),
                }
            }
            if self.buffer.len() > MAX_LINE {
                return Some(Err(LichessError::Network(
                    "a stream line is too long".into(),
                )));
            }
            match self.chunks.next().await? {
                Ok(chunk) => self.buffer.extend_from_slice(&chunk),
                Err(error) => return Some(Err(LichessError::Network(error))),
            }
        }
    }
}
