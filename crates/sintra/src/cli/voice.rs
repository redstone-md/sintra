//! Builds the Discord voice hub from `[voice]`, `[music]`,
//! `[channels.discord]` and `acl.toml`.

use sintra_channels::discord::{RecordingSettings, VoiceHub, VoiceSettings};
use sintra_config::Config;
use sintra_identity::Acl;
use sintra_media::{
    MusicCatalog, MusicSource, RadioBrowser, SourceKind, SourceRouter, SpotifyPages, YtDlp,
};
use sintra_shared::{ChannelId, StateStore};
use sintra_voice::{LoopbackSpeech, SoundBank, SpeechPort, VoiceMemory, VoicePreferences};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// The hub, or `None` when `[channels.discord] voice = false`. Must run
/// inside the Tokio runtime: the speech client connects in the background.
/// `config_path` resolves a relative `[speech] socket`, as `sintra-speech`
/// does, and is handed to the engine when this process starts it. Rooms are
/// saved to `state` for a restart when `[voice] restore` is on; the voices
/// people choose are saved there too. `sounds` play the `[звук:...]` tags,
/// `/sound` and `sound.play`.
pub fn hub(
    config: &Config,
    config_path: &Path,
    acl: &Acl,
    state: Arc<dyn StateStore>,
    sounds: Arc<SoundBank>,
    recordings: Option<sintra_recording::RecordingLibrary>,
) -> anyhow::Result<Option<VoiceHub>> {
    let discord = &config.channels.discord;
    if !discord.voice {
        return Ok(None);
    }
    let speech: Arc<dyn SpeechPort> = if config.voice.speech_loopback {
        tracing::info!("voice.speech_loopback: speech is a stand-in that only logs");
        Arc::new(LoopbackSpeech::default())
    } else {
        // The engine holds about 350 MB of models, so it is started when
        // the Discord adapter comes online, not here.
        Arc::new(super::speech::engine(config, config_path))
    };
    let follow = if discord.voice_auto_join {
        acl.directory
            .accounts_with_role(&ChannelId::new("discord"), "owner")
            .iter()
            .filter_map(|id| id.parse().ok())
            .collect()
    } else {
        Vec::new()
    };
    // Leaked once per process: songbird's yt-dlp input borrows the name for 'static.
    let ytdlp: &'static str = Box::leak(config.music.ytdlp.clone().into_boxed_str());
    let max_age = Duration::from_secs(u64::from(config.voice.restore_max_age_minutes) * 60);
    let preferences = Arc::new(VoicePreferences::new(
        Some(state.clone()),
        super::speech::defaults(config, config_path),
    ));
    let memory = config
        .voice
        .restore
        .then(|| VoiceMemory::new(state, max_age));
    Ok(Some(VoiceHub::new(VoiceSettings {
        speech,
        router: super::speech::router(config),
        conversation: super::speech::conversation(config),
        catalog: MusicCatalog::new(SourceRouter::new(sources(config, ytdlp)?)).with_spotify(
            Arc::new(SpotifyPages::new().map_err(|e| anyhow::anyhow!(e.message().to_owned()))?),
        ),
        volume_ceiling: config.voice.volume_ceiling,
        idle_leave: Duration::from_secs(u64::from(discord.voice_idle_minutes) * 60),
        follow,
        silence_tail: Duration::from_millis(u64::from(config.speech.end_of_turn_ms))
            + VoiceSettings::TAIL_MARGIN,
        ytdlp,
        default_request: config.music.default_request.clone(),
        memory,
        preferences,
        sounds,
        recording: recordings.map(|library| RecordingSettings {
            library,
            anyone_can_stop: config.recording.anyone_can_stop,
            nickname_indicator: config.recording.nickname_indicator,
        }),
    })))
}

/// The enabled music sources this build has. Links always go through yt-dlp.
fn sources(config: &Config, ytdlp: &str) -> anyhow::Result<Vec<Arc<dyn MusicSource>>> {
    let mut sources: Vec<Arc<dyn MusicSource>> = vec![Arc::new(YtDlp::urls(ytdlp))];
    for kind in &config.music.sources {
        match kind {
            SourceKind::Radio => sources.push(Arc::new(
                RadioBrowser::new().map_err(|e| anyhow::anyhow!(e.message().to_owned()))?,
            )),
            SourceKind::YouTube => sources.push(Arc::new(YtDlp::youtube(ytdlp))),
            SourceKind::SoundCloud => sources.push(Arc::new(YtDlp::soundcloud(ytdlp))),
            other => tracing::info!(source = ?other, "music source not available in this build"),
        }
    }
    Ok(sources)
}
