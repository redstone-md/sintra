//! What a running recording hears: each speaker's decoded voice, Sintra's
//! speech and sound clips as they start playing, and music as songbird
//! reads it.

use super::Room;
use sintra_recording::{LayerKey, Participant};
use sintra_voice::application::audio::{resample, to_f32};
use songbird::input::{AudioStream, AudioStreamError, AuxMetadata, Compose, Input};
use std::io::{Read, Seek, SeekFrom};
use std::sync::Weak;
use std::time::Instant;
use symphonia::core::io::MediaSource;

/// Header songbird's `RawAdapter` puts before raw `f32` PCM: a magic, the
/// rate and the channel count.
const RAW_MAGIC: &[u8; 8] = b"SbirdRaw";
const RAW_HEADER: usize = 16;
/// The rate the recorder keeps.
const RATE: u32 = sintra_recording::SAMPLE_RATE;

impl Room {
    /// A 20 ms tick of `user`'s decoded voice; the first one also names
    /// their layer.
    pub(super) fn record_voice(&self, user: u64, stereo: &[i16]) {
        let now = Instant::now();
        let mut recording = self.recording();
        let Some(active) = recording.as_mut() else {
            return;
        };
        if active.described.insert(user) {
            active.recorder.describe(self.participant(user));
        }
        active.recorder.voice(user, now, stereo);
    }

    /// A clip that starts playing now: speech or a sound.
    pub(super) fn record_clip(&self, key: LayerKey, pcm: &[i16], rate: u32) {
        let now = Instant::now();
        if self.recording().is_none() {
            return;
        }
        let mono = to_f32(pcm);
        let mono = if rate == RATE || rate == 0 {
            mono
        } else {
            resample(&mono, rate, RATE).unwrap_or_default()
        };
        if let Some(active) = self.recording().as_ref() {
            active.recorder.clip(key, now, mono);
        }
    }

    /// Sintra stopped speaking mid-clip: the rest was never heard.
    pub(super) fn record_cut(&self) {
        if let Some(active) = self.recording().as_ref() {
            active.recorder.cut(LayerKey::Sintra, Instant::now());
        }
    }

    /// Music read by songbird, at the level it plays at.
    fn record_music(&self, interleaved: &[f32], channels: usize) {
        let now = Instant::now();
        if let Some(active) = self.recording().as_ref() {
            active
                .recorder
                .music(now, interleaved, channels, self.mix().gain());
        }
    }

    /// Who `user` is, for their layer's label.
    pub(super) fn participant(&self, user: u64) -> Participant {
        let id = serenity::all::UserId::new(user);
        Participant {
            user,
            name: self.live.display_name(self.guild, id),
            person: self.live.sink.person(&self.live.channel, &user.to_string()),
        }
    }

    /// Wraps a music input so its raw PCM also reaches the recording. Only
    /// inputs decoded to raw PCM (yt-dlp tracks and recordings) can be
    /// heard this way; radio streams reach songbird still encoded.
    pub(super) fn tap_music(&self, input: Input) -> Input {
        match input {
            Input::Lazy(inner) => Input::Lazy(Box::new(Tapped {
                inner,
                room: self.me.clone(),
            })),
            other => other,
        }
    }
}

/// A lazy input whose stream is tapped once opened.
struct Tapped {
    inner: Box<dyn Compose>,
    room: Weak<Room>,
}

impl Tapped {
    fn wrap(&self, stream: AudioStream<Box<dyn MediaSource>>) -> AudioStream<Box<dyn MediaSource>> {
        AudioStream {
            input: Box::new(TapSource {
                inner: stream.input,
                room: self.room.clone(),
                header: Vec::with_capacity(RAW_HEADER),
                channels: None,
                carry: Vec::new(),
                position: 0,
            }),
        }
    }
}

#[async_trait::async_trait]
impl Compose for Tapped {
    fn create(&mut self) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        let stream = self.inner.create()?;
        Ok(self.wrap(stream))
    }

    async fn create_async(
        &mut self,
    ) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        let stream = self.inner.create_async().await?;
        Ok(self.wrap(stream))
    }

    fn should_create_async(&self) -> bool {
        self.inner.should_create_async()
    }

    async fn aux_metadata(&mut self) -> Result<AuxMetadata, AudioStreamError> {
        self.inner.aux_metadata().await
    }
}

/// Passes bytes through to songbird and hands the PCM after the raw
/// header to the room. A stream without the header is passed through
/// untouched.
struct TapSource {
    inner: Box<dyn MediaSource>,
    room: Weak<Room>,
    header: Vec<u8>,
    /// Channel count once a 48 kHz raw header was read; `Some(0)` turns
    /// the tap off for anything else.
    channels: Option<usize>,
    /// Bytes of a sample frame split across reads.
    carry: Vec<u8>,
    /// Bytes read so far.
    position: u64,
}

impl TapSource {
    fn feed(&mut self, mut bytes: &[u8]) {
        if self.channels.is_none() {
            let take = (RAW_HEADER - self.header.len()).min(bytes.len());
            self.header.extend_from_slice(&bytes[..take]);
            bytes = &bytes[take..];
            if self.header.len() < RAW_HEADER {
                return;
            }
            let word = |at: usize| {
                u32::from_le_bytes([
                    self.header[at],
                    self.header[at + 1],
                    self.header[at + 2],
                    self.header[at + 3],
                ])
            };
            let raw = self.header.starts_with(RAW_MAGIC) && word(8) == RATE;
            self.channels = Some(if raw { word(12) as usize } else { 0 });
        }
        let Some(channels) = self.channels.filter(|c| *c > 0) else {
            return;
        };
        let Some(room) = self.room.upgrade() else {
            return;
        };
        self.carry.extend_from_slice(bytes);
        let whole = self.carry.len() / (4 * channels) * (4 * channels);
        let samples: Vec<f32> = self.carry[..whole]
            .chunks_exact(4)
            .map(|b| f32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        self.carry.drain(..whole);
        room.record_music(&samples, channels);
    }
}

impl Read for TapSource {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let read = self.inner.read(buffer)?;
        self.position += read as u64;
        self.feed(&buffer[..read]);
        Ok(read)
    }
}

impl Seek for TapSource {
    fn seek(&mut self, position: SeekFrom) -> std::io::Result<u64> {
        let moved = self.inner.seek(position)?;
        // Raw sources are read once from start to end; after a real jump
        // the frame alignment is unknown, so the tap stops.
        if moved != self.position {
            self.channels = Some(0);
            self.position = moved;
        }
        Ok(moved)
    }
}

impl MediaSource for TapSource {
    fn is_seekable(&self) -> bool {
        self.inner.is_seekable()
    }

    fn byte_len(&self) -> Option<u64> {
        self.inner.byte_len()
    }
}
