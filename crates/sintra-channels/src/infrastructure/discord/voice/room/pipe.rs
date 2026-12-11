//! Catalogue tracks decoded by a `yt-dlp | ffmpeg` pipe, with the programs'
//! diagnostics captured instead of written to the service's stderr.

use songbird::input::{
    AudioStream, AudioStreamError, AuxMetadata, ChildContainer, Compose, RawAdapter, YoutubeDl,
};
use std::ffi::OsStr;
use std::io::{BufRead, BufReader, Read};
use std::process::{Child, ChildStderr, Command, Stdio};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use symphonia::core::io::{MediaSource, ReadOnlySource};

/// Sample rate and channel count ffmpeg decodes music to for songbird.
const MUSIC_RATE: u32 = 48_000;
const MUSIC_CHANNELS: u32 = 2;
/// Diagnostics kept per program for the warning: its last lines.
const STDERR_KEEP: usize = 1_000;

/// yt-dlp piped through ffmpeg into songbird's raw f32 PCM format.
///
/// SoundCloud serves AAC as multi-frame ADTS HLS segments. Symphonia accepts
/// only one AAC frame in an ADTS packet, so songbird's own yt-dlp/HLS input
/// rejects those tracks before the first sound. ffmpeg handles the same HLS
/// correctly; decoding it here also normalizes every catalog source to PCM.
pub(super) struct FfmpegYtDlp {
    ytdlp: &'static str,
    client: reqwest_serenity::Client,
    locator: String,
    /// Where to begin, for a track resumed after a restart.
    start: Duration,
    metadata: Option<AuxMetadata>,
}

impl FfmpegYtDlp {
    pub(super) fn new(
        ytdlp: &'static str,
        client: reqwest_serenity::Client,
        locator: String,
        start: Duration,
    ) -> Self {
        Self {
            ytdlp,
            client,
            locator,
            start,
            metadata: None,
        }
    }

    fn fail(message: impl Into<String>) -> AudioStreamError {
        AudioStreamError::Fail(message.into().into())
    }
}

/// The pipe's output. Dropping it, which songbird does on skip, stop and at
/// the end of a track, marks the track as no longer wanted before the
/// container kills the programs, so the broken pipes that follow are not
/// reported as failures.
struct Watched {
    children: ChildContainer,
    unwanted: Arc<AtomicBool>,
}

impl Read for Watched {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        self.children.read(buffer)
    }
}

impl Drop for Watched {
    fn drop(&mut self) {
        self.unwanted.store(true, Ordering::SeqCst);
    }
}

/// Reads a program's stderr to its end in a thread and logs a warning with
/// its last lines when it wrote any while the track was still wanted. Both
/// programs run quiet, so anything written is an error.
pub(super) fn watch_stderr(
    program: &'static str,
    stderr: Option<ChildStderr>,
    unwanted: Arc<AtomicBool>,
) {
    let Some(stderr) = stderr else {
        return;
    };
    std::thread::spawn(move || {
        let mut tail = String::new();
        for line in BufReader::new(stderr).lines().map_while(Result::ok) {
            tail.push_str(line.trim_end());
            tail.push('\n');
            if tail.len() > STDERR_KEEP {
                let cut = tail.len() - STDERR_KEEP;
                let cut = (cut..tail.len())
                    .find(|i| tail.is_char_boundary(*i))
                    .unwrap_or(0);
                tail.drain(..cut);
            }
        }
        let tail = tail.trim();
        if !tail.is_empty() && !unwanted.load(Ordering::SeqCst) {
            tracing::warn!(program, stderr = %tail, "music decoder failed while playing");
        }
    });
}

/// ffmpeg decoding `input` from `start` into the raw PCM songbird mixes.
pub(super) fn decoder(input: &OsStr, start: Duration) -> Command {
    let mut decoder = Command::new("ffmpeg");
    decoder.args(["-hide_banner", "-nostats", "-loglevel", "error"]);
    if !start.is_zero() {
        // On a pipe ffmpeg decodes up to the position and drops it, which
        // is far quicker than real time and needs no seekable source.
        decoder.args(["-ss", &format!("{:.3}", start.as_secs_f64())]);
    }
    decoder.arg("-i").arg(input).args([
        "-vn",
        "-f",
        "f32le",
        "-acodec",
        "pcm_f32le",
        "-ac",
        "2",
        "-ar",
        "48000",
        "pipe:1",
    ]);
    decoder
}

/// Songbird's input over programs whose last one writes the raw PCM of
/// [`decoder`]; `unwanted` marks the track as no longer played.
pub(super) fn raw_stream(
    children: Vec<Child>,
    unwanted: Arc<AtomicBool>,
) -> AudioStream<Box<dyn MediaSource>> {
    let children = ChildContainer::new(children);
    let source = ReadOnlySource::new(Watched { children, unwanted });
    AudioStream {
        input: Box::new(RawAdapter::new(source, MUSIC_RATE, MUSIC_CHANNELS)),
    }
}

#[async_trait::async_trait]
impl Compose for FfmpegYtDlp {
    fn create(&mut self) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        Err(AudioStreamError::Unsupported)
    }

    async fn create_async(
        &mut self,
    ) -> Result<AudioStream<Box<dyn MediaSource>>, AudioStreamError> {
        let unwanted = Arc::new(AtomicBool::new(false));
        let mut download = Command::new(self.ytdlp)
            .args([
                "--ignore-config",
                "--quiet",
                "--no-progress",
                "--no-warnings",
                "-f",
                "ba[abr>0][vcodec=none]/best",
                "--no-playlist",
                "-o",
                "-",
                "--",
            ])
            .arg(&self.locator)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| Self::fail(format!("cannot start yt-dlp: {e}")))?;
        watch_stderr("yt-dlp", download.stderr.take(), unwanted.clone());
        let Some(stdout) = download.stdout.take() else {
            unwanted.store(true, Ordering::SeqCst);
            let _ = download.kill();
            return Err(Self::fail("yt-dlp did not expose its output"));
        };
        let decoder = decoder("pipe:0".as_ref(), self.start)
            .stdin(Stdio::from(stdout))
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn();
        let mut decoder = match decoder {
            Ok(decoder) => decoder,
            Err(error) => {
                unwanted.store(true, Ordering::SeqCst);
                let _ = download.kill();
                let _ = download.wait();
                return Err(Self::fail(format!("cannot start ffmpeg: {error}")));
            }
        };
        watch_stderr("ffmpeg", decoder.stderr.take(), unwanted.clone());
        // The last child is the byte source; killing it closes yt-dlp's pipe too.
        Ok(raw_stream(vec![download, decoder], unwanted))
    }

    fn should_create_async(&self) -> bool {
        true
    }

    async fn aux_metadata(&mut self) -> Result<AuxMetadata, AudioStreamError> {
        if let Some(metadata) = &self.metadata {
            return Ok(metadata.clone());
        }
        let mut query =
            YoutubeDl::new_ytdl_like(self.ytdlp, self.client.clone(), self.locator.clone())
                .user_args(vec!["--ignore-config".into()]);
        let metadata = query.aux_metadata().await?;
        self.metadata = Some(metadata.clone());
        Ok(metadata)
    }
}
