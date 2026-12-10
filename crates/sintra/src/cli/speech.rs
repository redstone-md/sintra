//! Wiring to the local speech engine and the voice router, shared by
//! `sintra serve` and `sintra voice-test`.

use sintra_config::{Config, ListenMode};
use sintra_voice::domain::speech::Endpoint;
use sintra_voice::{
    Addressing, FastPath, ListenModes, SocketSpeech, SpeechCommand, SpeechProcess, VoiceRouter,
};
use std::path::{Path, PathBuf};

/// The executable's name, looked up beside `sintra` and then on PATH.
const ENGINE: &str = "sintra-speech";

/// A client of `sintra-speech`. With `start`, `[speech] spawn` (the
/// default) and no `tcp`, the engine is started and restarted by this
/// process; with `tcp` it runs on another machine. Must run inside the
/// Tokio runtime.
pub fn engine(config: &Config, config_path: &Path, start: bool) -> SocketSpeech {
    let dir = config_path.parent().unwrap_or(Path::new("."));
    let speech = &config.speech;
    if let Some(addr) = speech.tcp {
        let endpoint = Endpoint::Tcp(addr);
        tracing::info!(%endpoint, "speech engine on the network");
        return SocketSpeech::connect(endpoint);
    }
    let socket = dir.join(&speech.socket);
    let client = SocketSpeech::connect(Endpoint::Unix(socket.clone()));
    let spawn = start && speech.spawn;
    tracing::info!(socket = %socket.display(), spawn, "speech engine");
    if !spawn {
        return client;
    }
    let binary = match &speech.binary {
        Some(path) => dir.join(path),
        None => beside_self().unwrap_or_else(|| PathBuf::from(ENGINE)),
    };
    client.supervising(SpeechProcess::spawn(SpeechCommand {
        binary,
        config: config_path.to_path_buf(),
        socket,
    }))
}

/// `sintra-speech` in the directory of the running `sintra`, where the
/// release archive puts it.
fn beside_self() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?.parent()?.join(ENGINE);
    path.is_file().then_some(path)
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
