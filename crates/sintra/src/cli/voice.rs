//! Builds the Discord voice hub from `[voice]`, `[music]`,
//! `[channels.discord]` and `acl.toml`.

use sintra_channels::discord::{VoiceHub, VoiceSettings};
use sintra_config::{Config, ListenMode};
use sintra_identity::Acl;
use sintra_media::{MusicCatalog, MusicSource, RadioBrowser, SourceKind, SourceRouter, YtDlp};
use sintra_shared::ChannelId;
use sintra_voice::domain::speech::Endpoint;
use sintra_voice::{
    Addressing, FastPath, ListenModes, LoopbackSpeech, SocketSpeech, SpeechPort, VoiceRouter,
};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

/// The hub, or `None` when `[channels.discord] voice = false`. Must run
/// inside the Tokio runtime: the speech client connects in the background.
/// `config_dir` resolves a relative `[speech] socket`, as `sintra-speech` does.
pub fn hub(config: &Config, config_dir: &Path, acl: &Acl) -> anyhow::Result<Option<VoiceHub>> {
    let discord = &config.channels.discord;
    if !discord.voice {
        return Ok(None);
    }
    let speech: Arc<dyn SpeechPort> = if config.voice.speech_loopback {
        tracing::info!("voice.speech_loopback: speech is a stand-in that only logs");
        Arc::new(LoopbackSpeech::default())
    } else {
        let endpoint = match config.speech.tcp {
            Some(addr) => Endpoint::Tcp(addr),
            None => Endpoint::Unix(config_dir.join(&config.speech.socket)),
        };
        tracing::info!(%endpoint, "speech engine");
        Arc::new(SocketSpeech::connect(endpoint))
    };
    let addressing = if config.voice.names.is_empty() {
        Addressing::default()
    } else {
        Addressing::new(config.voice.names.clone())
    };
    let modes = ListenModes {
        wake: config.voice.listen.contains(&ListenMode::Wake),
        addressed: config.voice.listen.contains(&ListenMode::Addressed),
        open: config.voice.listen.contains(&ListenMode::Open),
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
    Ok(Some(VoiceHub::new(VoiceSettings {
        speech,
        router: VoiceRouter::new(addressing, FastPath::default(), modes),
        catalog: MusicCatalog::new(SourceRouter::new(sources(config, ytdlp)?)),
        volume_ceiling: config.voice.volume_ceiling,
        idle_leave: Duration::from_secs(u64::from(discord.voice_idle_minutes) * 60),
        follow,
        ytdlp,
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
