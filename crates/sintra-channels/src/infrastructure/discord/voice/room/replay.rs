//! Recordings played back into the room: a local Opus file decoded by
//! ffmpeg into the same raw PCM music plays as, queued like a track.

use super::Room;
use super::pipe::{decoder, raw_stream, watch_stderr};
use super::requests::open_first;
use sintra_media::{SourceKind, Track};
use sintra_recording::Manifest;
use sintra_shared::DomainError;
use sintra_voice::{RecordingReport, VoiceReport};
use songbird::input::{AudioStream, AudioStreamError, AuxMetadata, Compose};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;
use symphonia::core::io::MediaSource;

/// A local audio file decoded by ffmpeg, `start` into it.
pub(super) struct LocalFile {
    path: PathBuf,
    start: Duration,
}

impl LocalFile {
    pub(super) fn new(path: impl Into<PathBuf>, start: Duration) -> Self {
        Self {
            path: path.into(),
            start,
        }
    }
}

#[async_trait::async_trait]
impl Compose for LocalFile {
    fn create(&mut self) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        Err(AudioStreamError::Unsupported)
    }

    async fn create_async(
        &mut self,
    ) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        let unwanted = Arc::new(AtomicBool::new(false));
        let mut child = decoder(self.path.as_os_str(), self.start)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| AudioStreamError::Fail(format!("cannot start ffmpeg: {e}").into()))?;
        watch_stderr("ffmpeg", child.stderr.take(), unwanted.clone());
        Ok(raw_stream(vec![child], unwanted))
    }

    fn should_create_async(&self) -> bool {
        true
    }

    async fn aux_metadata(&mut self) -> Result<AuxMetadata, AudioStreamError> {
        Ok(AuxMetadata::default())
    }
}

impl Room {
    /// Queues a recording, its `layer` or the mix, as a track.
    pub(crate) async fn play_recording(
        &self,
        recording: Option<&str>,
        layer: Option<&str>,
    ) -> Result<VoiceReport, DomainError> {
        let not_found = || VoiceReport::Recording(RecordingReport::NoRecording);
        let Some(settings) = &self.settings.recording else {
            return Ok(VoiceReport::Recording(RecordingReport::Disabled));
        };
        let library = &settings.library;
        let Some(manifest) = pick(&library.list(), recording, |id| library.is_active(id)) else {
            return Ok(not_found());
        };
        let Some((layer, label)) = pick_layer(&manifest, layer) else {
            return Ok(not_found());
        };
        let path = library.audio(&manifest.id, &layer)?;
        let title = format!("{} {} · {label}", manifest.room.name, started(&manifest));
        let track = Track {
            title: title.clone(),
            source: SourceKind::Local,
            locator: path.display().to_string(),
            live: false,
        };
        let found = open_first(
            vec![track],
            &self.settings,
            self.live.client.clone(),
            Duration::ZERO,
        )
        .await?;
        self.enqueue(found, Duration::ZERO).await;
        tracing::info!(guild = %self.guild, recording = %manifest.id, %layer, "playing a recording");
        Ok(VoiceReport::Recording(RecordingReport::Playing(title)))
    }
}

/// When a recording started, in this machine's time zone.
pub(crate) fn started(manifest: &Manifest) -> String {
    manifest
        .started_at
        .to_zoned_datetime(jiff::tz::TimeZone::system())
        .strftime("%Y-%m-%d %H:%M")
        .to_string()
}

/// The recording `wanted` names: a number in the list (1 is the newest),
/// an id or its start; `None` is the newest finished one.
pub(crate) fn pick(
    all: &[Manifest],
    wanted: Option<&str>,
    active: impl Fn(&str) -> bool,
) -> Option<Manifest> {
    let wanted = wanted.map(str::trim).filter(|w| !w.is_empty());
    let found = match wanted {
        None => all.iter().find(|m| !active(&m.id)),
        Some(w) => match w.parse::<usize>() {
            Ok(n) if (1..=all.len()).contains(&n) => all.get(n - 1),
            _ => all.iter().find(|m| m.id.starts_with(w)),
        },
    };
    found.filter(|m| !active(&m.id)).cloned()
}

/// The layer id and label `wanted` names, by id or a speaker's name;
/// `None` is the mix.
fn pick_layer(manifest: &Manifest, wanted: Option<&str>) -> Option<(String, String)> {
    let Some(wanted) = wanted
        .map(str::trim)
        .filter(|w| !w.is_empty() && *w != "mix")
    else {
        return Some(("mix".into(), "mix".into()));
    };
    let wanted = wanted.to_lowercase();
    manifest
        .layers
        .iter()
        .find(|l| l.id == wanted || l.label.to_lowercase().contains(&wanted))
        .map(|l| (l.id.clone(), l.label.clone()))
}
