//! Wires the soundpad: the directory and length cap from `[voice]`,
//! ffmpeg, and the internet sources behind the guarded client.

use sintra_config::{Config, SecretStore};
use sintra_soundpad::{
    FetchLimits, Ffmpeg, Freesound, MyInstants, SoundFetcher, SoundSource, Soundpad,
    SoundpadSettings, YtDlpClipper,
};
use sintra_voice::SoundBank;
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// The ffmpeg program; music playback finds it on `PATH` the same way.
const FFMPEG: &str = "ffmpeg";

/// The soundpad as the voice side plays it and as tools and the dashboard
/// fill it.
pub struct Sounds {
    /// Soundpad sounds, then synthesized tones.
    pub bank: Arc<SoundBank>,
    /// Internet search and downloads into the soundpad.
    pub fetcher: Arc<SoundFetcher>,
}

/// The soundpad of `[voice] soundpad_dir`, decoded by ffmpeg.
pub fn soundpad(config: &Config, config_path: &Path) -> Arc<Soundpad> {
    let settings = SoundpadSettings {
        dir: config.voice.soundpad_path(config_path),
        max_length: Duration::from_secs(u64::from(config.voice.soundpad_max_seconds)),
    };
    tracing::info!(dir = %settings.dir.display(), "soundpad");
    Arc::new(Soundpad::open(settings, Arc::new(Ffmpeg::new(FFMPEG))))
}

/// The soundpad with its internet sources: MyInstants always, Freesound
/// when `FREESOUND_API_KEY` is set, video links through `[music] ytdlp`.
/// Needs the TLS provider installed.
pub fn sounds(
    config: &Config,
    config_path: &Path,
    secrets: Arc<SecretStore>,
) -> anyhow::Result<Sounds> {
    let pad = soundpad(config, config_path);
    let http = sintra_tools::guarded_downloader()
        .map_err(|e| anyhow::anyhow!("cannot build the download client: {}", e.message()))?;
    let keys = Arc::new(move |name: &str| secrets.get(name));
    let sources: Vec<Arc<dyn SoundSource>> = vec![
        Arc::new(MyInstants::new(http.clone())),
        Arc::new(Freesound::new(http.clone(), keys)),
    ];
    let clipper = YtDlpClipper::new(config.music.ytdlp.clone(), FFMPEG);
    let fetcher = SoundFetcher::new(pad.clone(), http, sources, FetchLimits::default())
        .with_clipper(Arc::new(clipper));
    Ok(Sounds {
        bank: Arc::new(SoundBank::with_soundpad(pad)),
        fetcher: Arc::new(fetcher),
    })
}
