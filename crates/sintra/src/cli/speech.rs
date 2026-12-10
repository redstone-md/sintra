//! Wiring to the local speech engine and the voice router, shared by
//! `sintra serve` and `sintra voice-test`.

use sintra_config::{Config, ListenMode};
use sintra_voice::domain::speech::Endpoint;
use sintra_voice::domain::speech::catalog::{self, ModelKind};
use sintra_voice::{
    Addressing, FastPath, ListenModes, SocketSpeech, SpeechCommand, SpeechDefaults, VoiceRouter,
};
use std::path::{Path, PathBuf};

/// The executable's name, looked up beside `sintra` and then on PATH.
const ENGINE: &str = "sintra-speech";

/// A client of `sintra-speech`. With `[speech] spawn` (the default) and no
/// `tcp`, this process starts the engine on `SpeechPort::start` and
/// restarts it; with `tcp` it runs on another machine. Must run inside the
/// Tokio runtime.
pub fn engine(config: &Config, config_path: &Path) -> SocketSpeech {
    let dir = config_path.parent().unwrap_or(Path::new("."));
    let speech = &config.speech;
    if let Some(addr) = speech.tcp {
        let endpoint = Endpoint::Tcp(addr);
        tracing::info!(%endpoint, "speech engine on the network");
        return SocketSpeech::connect(endpoint);
    }
    let socket = dir.join(&speech.socket);
    let client = SocketSpeech::connect(Endpoint::Unix(socket.clone()));
    let spawn = speech.spawn;
    tracing::info!(socket = %socket.display(), spawn, "speech engine");
    if !spawn {
        return client;
    }
    client.supervising(SpeechCommand {
        binary: binary(config, config_path),
        config: config_path.to_path_buf(),
        socket,
    })
}

/// The engine executable: `[speech] binary` beside the configuration, else
/// next to `sintra`, else `sintra-speech` on PATH.
pub fn binary(config: &Config, config_path: &Path) -> PathBuf {
    let dir = config_path.parent().unwrap_or(Path::new("."));
    match &config.speech.binary {
        Some(path) => dir.join(path),
        None => beside_self().unwrap_or_else(|| PathBuf::from(ENGINE)),
    }
}

/// `sintra-speech` in the directory of the running `sintra`, where the
/// release archive puts it.
fn beside_self() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?.parent()?.join(ENGINE);
    path.is_file().then_some(path)
}

/// What voice choices need from `[speech]`. Installed voices are checked in
/// the local model directory unless the engine runs on another machine.
pub fn defaults(config: &Config, config_path: &Path) -> SpeechDefaults {
    let speech = &config.speech;
    let voices = speech
        .locales
        .iter()
        .map(|&locale| {
            let name = speech
                .tts
                .get(locale)
                .unwrap_or_else(|| catalog::default_for(ModelKind::Tts, locale));
            (locale, name.to_string())
        })
        .collect();
    SpeechDefaults {
        voices,
        speed: speech.tts_speed(),
        models_dir: speech.tcp.is_none().then(|| speech.models_dir(config_path)),
    }
}

/// The router from `[voice] names` and `listen`.
pub fn router(config: &Config) -> VoiceRouter {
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
    VoiceRouter::new(addressing, FastPath::default(), modes)
}
