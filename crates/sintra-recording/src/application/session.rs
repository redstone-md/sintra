//! One recording as it is written: layers placed on the timeline, encoded
//! frame by frame together with their mix, and the manifest.
//!
//! The session is synchronous and works in sample positions, so it can be
//! driven by the recorder thread's clock or, in tests, by hand.

use crate::application::layer_track::LayerTrack;
use crate::domain::layer::{LayerKey, Participant};
use crate::domain::manifest::{
    FileEntry, LayerEntry, MANIFEST_VERSION, Manifest, Marker, MarkerKind, PEAK_MS,
    RecordingStatus, RoomInfo, StopReason,
};
use crate::domain::pcm::{FRAME, SAMPLE_RATE, millis, samples};
use crate::infrastructure::manifest_file;
use crate::infrastructure::track_file::TrackFile;
use jiff::{SignedDuration, Timestamp};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Folder of the layer files inside a recording.
pub const LAYERS_DIR: &str = "layers";
/// Bitrate of the mix.
const MIX_BITRATE: i32 = 64_000;
/// A pause this long before sound makes it a new turn.
const TURN_GAP_MS: u64 = 1_000;
/// Sound after this much quiet, while Sintra speaks, interrupts her.
const BARGE_GAP_MS: u64 = 200;
/// Markers kept per recording; later ones are dropped.
const MAX_MARKERS: usize = 5_000;

/// What a recording starts with.
#[derive(Debug, Clone)]
pub struct SessionStart {
    /// Folder name, a UUID v7.
    pub id: String,
    /// The voice channel.
    pub room: RoomInfo,
    /// Who started it.
    pub started_by: Option<String>,
    /// Wall-clock start.
    pub started_at: Timestamp,
}

/// A recording being written.
pub struct Session {
    dir: PathBuf,
    manifest: Manifest,
    /// Layers in the order they first had sound.
    layers: Vec<LayerTrack>,
    mix: TrackFile,
    /// Samples encoded on every layer and the mix.
    position: u64,
    participants: HashMap<u64, Participant>,
}

impl Session {
    /// Creates the recording's folder under `root`, the mix and the first
    /// manifest.
    pub fn create(root: &Path, start: SessionStart) -> std::io::Result<Self> {
        let dir = root.join(&start.id);
        std::fs::create_dir_all(dir.join(LAYERS_DIR))?;
        let mix = TrackFile::create(&dir, "mix", MIX_BITRATE, 0)?;
        let manifest = Manifest {
            version: MANIFEST_VERSION,
            id: start.id,
            status: RecordingStatus::Recording,
            room: start.room,
            started_by: start.started_by,
            started_at: start.started_at,
            ended_at: None,
            stop_reason: None,
            sample_rate: SAMPLE_RATE,
            duration_ms: 0,
            peak_ms: PEAK_MS,
            mix: mix.entry(),
            layers: Vec::new(),
            markers: Vec::new(),
            dropped_frames: 0,
        };
        let session = Self {
            dir,
            manifest,
            layers: Vec::new(),
            mix,
            position: 0,
            participants: HashMap::new(),
        };
        manifest_file::save(&session.dir, &session.manifest)?;
        Ok(session)
    }

    /// The recording's id.
    pub fn id(&self) -> &str {
        &self.manifest.id
    }

    /// Samples encoded so far.
    pub fn position(&self) -> u64 {
        self.position
    }

    /// Names a speaker's layer.
    pub fn describe(&mut self, participant: Participant) {
        self.participants.insert(participant.user, participant);
    }

    /// Places `pcm` (mono, 48 kHz) heard at sample `at` on `key`'s layer.
    pub fn push(&mut self, key: LayerKey, at: u64, pcm: Vec<f32>) -> std::io::Result<()> {
        let index = self.layer(key)?;
        let sintra_sound = self
            .layers
            .iter()
            .find(|l| l.key == LayerKey::Sintra)
            .and_then(|l| l.last_sound_end);
        let track = &mut self.layers[index];
        let before = track.last_sound_end;
        let (start, loud) = track.place(at, pcm);
        let after = |gap_ms| before.is_none_or(|end| start > end + samples(gap_ms));
        let speaker = matches!(key, LayerKey::Speaker(_));
        let kind = if !loud || self.manifest.markers.len() >= MAX_MARKERS {
            return Ok(());
        } else if speaker && after(BARGE_GAP_MS) && sintra_sound.is_some_and(|end| end > start) {
            MarkerKind::Interruption
        } else if (speaker || key == LayerKey::Sintra) && after(TURN_GAP_MS) {
            MarkerKind::Turn
        } else {
            return Ok(());
        };
        self.manifest.markers.push(Marker {
            at_ms: millis(start),
            kind,
            layer: key.id(),
        });
        Ok(())
    }

    /// Drops what `key`'s layer holds from sample `at` on.
    pub fn cut(&mut self, key: LayerKey, at: u64) {
        if let Some(track) = self.layers.iter_mut().find(|l| l.key == key) {
            track.cut(at);
        }
    }

    /// Encodes every layer and the mix up to sample `until`, in whole frames.
    pub fn advance(&mut self, until: u64) -> std::io::Result<()> {
        let mut frame = [0.0f32; FRAME];
        let mut mix = [0.0f32; FRAME];
        while self.position + FRAME as u64 <= until {
            mix.fill(0.0);
            for track in &mut self.layers {
                track.next_frame(&mut frame);
                track.file.write(&frame)?;
                for (m, s) in mix.iter_mut().zip(frame.iter()) {
                    *m += s;
                }
            }
            for sample in &mut mix {
                *sample = sample.clamp(-1.0, 1.0);
            }
            self.mix.write(&mix)?;
            self.position += FRAME as u64;
        }
        Ok(())
    }

    /// Updates the manifest on disk with what is written so far.
    pub fn snapshot(&mut self, dropped_frames: u64) -> std::io::Result<()> {
        self.mix.flush()?;
        let mut files = Vec::with_capacity(self.layers.len());
        for track in &mut self.layers {
            track.file.flush()?;
            files.push((track.key, track.voiced, track.file.entry()));
        }
        self.manifest.layers = entries(&self.participants, files);
        self.manifest.mix = self.mix.entry();
        self.manifest.duration_ms = millis(self.position);
        self.manifest.dropped_frames = dropped_frames;
        manifest_file::save(&self.dir, &self.manifest)
    }

    /// Bytes written by the last snapshot.
    pub fn bytes(&self) -> u64 {
        self.manifest.bytes()
    }

    /// Encodes up to `until`, drops anything placed later, closes the
    /// files and writes the final manifest.
    pub fn finish(
        mut self,
        until: u64,
        reason: StopReason,
        dropped_frames: u64,
    ) -> std::io::Result<Manifest> {
        self.advance(until)?;
        let Self {
            dir,
            mut manifest,
            layers,
            mix,
            position,
            participants,
        } = self;
        let mut files = Vec::with_capacity(layers.len());
        for track in layers {
            let (key, voiced) = (track.key, track.voiced);
            files.push((key, voiced, track.file.finish()?));
        }
        manifest.layers = entries(&participants, files);
        manifest.mix = mix.finish()?;
        manifest.duration_ms = millis(position);
        manifest.dropped_frames = dropped_frames;
        manifest.status = RecordingStatus::Complete;
        manifest.stop_reason = Some(reason);
        let duration = SignedDuration::from_millis(manifest.duration_ms as i64);
        manifest.ended_at = manifest.started_at.checked_add(duration).ok();
        manifest_file::save(&dir, &manifest)?;
        Ok(manifest)
    }

    /// The index of `key`'s layer, created and caught up with silence on
    /// first use.
    fn layer(&mut self, key: LayerKey) -> std::io::Result<usize> {
        if let Some(index) = self.layers.iter().position(|l| l.key == key) {
            return Ok(index);
        }
        let name = format!("{LAYERS_DIR}/{}", key.id());
        let serial = self.layers.len() as u32 + 1;
        let file = TrackFile::create(&self.dir, &name, key.kind().bitrate(), serial)?;
        let mut track = LayerTrack::new(key, file);
        track.pad_to(self.position)?;
        self.layers.push(track);
        Ok(self.layers.len() - 1)
    }
}

/// Manifest entries of layers, named after their participants.
fn entries(
    participants: &HashMap<u64, Participant>,
    files: Vec<(LayerKey, u64, FileEntry)>,
) -> Vec<LayerEntry> {
    files
        .into_iter()
        .map(|(key, voiced, audio)| {
            let user = match key {
                LayerKey::Speaker(user) => Some(user),
                _ => None,
            };
            let participant = user.and_then(|user| participants.get(&user));
            LayerEntry {
                id: key.id(),
                kind: key.kind(),
                label: participant.map_or_else(|| key.default_label(), |p| p.name.clone()),
                user: user.map(|u| u.to_string()),
                person: participant.and_then(|p| p.person.clone()),
                audio,
                voiced_ms: millis(voiced),
            }
        })
        .collect()
}
