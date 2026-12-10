//! Stand-ins for ffmpeg and the network in the soundpad's tests.

use crate::application::library::{Soundpad, SoundpadSettings};
use crate::application::ports::{Decoder, Download, Downloaded, Downloader};
use crate::domain::audio::{Pcm, RATE};
use async_trait::async_trait;
use sintra_shared::DomainError;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// Reads a file as one second of loud tone per byte; refuses HTML.
pub struct FakeDecoder;

#[async_trait]
impl Decoder for FakeDecoder {
    async fn decode(&self, path: &Path, limit: Duration) -> Result<Pcm, DomainError> {
        let bytes = std::fs::read(path).map_err(|e| DomainError::invalid(e.to_string()))?;
        if bytes.starts_with(b"<html") {
            return Err(DomainError::invalid("no audio stream"));
        }
        let seconds = (bytes.len() as f32).min(limit.as_secs_f32());
        let n = (seconds * RATE as f32) as usize;
        Ok(Pcm::new((0..n).map(|i| (i as f32 * 0.03).sin()).collect()))
    }
}

/// A soundpad in `dir` with a ten-second cap and the fake decoder.
pub fn pad(dir: &Path) -> Soundpad {
    let settings = SoundpadSettings {
        dir: dir.to_path_buf(),
        max_length: Duration::from_secs(10),
    };
    Soundpad::open(settings, Arc::new(FakeDecoder))
}

/// Answers each URL with a fixed content type and body.
pub struct Site(pub Vec<(&'static str, &'static str, Vec<u8>)>);

#[async_trait]
impl Downloader for Site {
    async fn get(&self, request: Download) -> Result<Downloaded, DomainError> {
        let (_, content_type, body) = self
            .0
            .iter()
            .find(|(prefix, _, _)| request.url.as_str().starts_with(prefix))
            .ok_or_else(|| DomainError::unavailable("not found"))?;
        let cut = body.len() > request.max_bytes;
        Ok(Downloaded {
            url: request.url,
            content_type: Some((*content_type).to_owned()),
            body: body.iter().copied().take(request.max_bytes).collect(),
            cut,
        })
    }
}
