//! The `[speech]` section resolved against the profile and the model catalog.

use crate::domain::catalog::{self, ModelKind, ModelSpec};
use sintra_config::{Profile, SpeechConfig};
use sintra_shared::Locale;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

/// The name as each recognizer should hear it, when `[voice] names` is unset.
const DEFAULT_NAMES: &[&str] = &["синтра", "sintra"];

/// Everything `sintra-speech` needs to start.
#[derive(Debug, Clone)]
pub struct Settings {
    /// Unix socket path.
    pub socket: PathBuf,
    /// Optional TCP address.
    pub tcp: Option<SocketAddr>,
    /// Model directory.
    pub models_dir: PathBuf,
    /// Language used when a stream does not name one.
    pub default_locale: Locale,
    /// Voice activity model.
    pub vad: &'static ModelSpec,
    /// Recognizer per loaded language.
    pub stt: Vec<(Locale, &'static ModelSpec)>,
    /// Voice per loaded language.
    pub tts: Vec<(Locale, &'static ModelSpec)>,
    /// ONNX threads per recognition stream.
    pub stt_threads: usize,
    /// ONNX threads for synthesis.
    pub tts_threads: usize,
    /// Recognizers decoding at the same moment; more wait their turn.
    pub max_decoders: usize,
    /// Open input streams per connection.
    pub max_streams: usize,
    /// Silence that ends a turn, in seconds.
    pub end_of_turn: f32,
    /// Spellings of the assistant's name that recognition is biased toward.
    pub names: Vec<String>,
    /// Bias per name token; 0 turns it off.
    pub name_boost: f32,
}

impl Settings {
    /// Resolves the `[speech]` section of the configuration at `config_path`.
    /// Relative paths are taken beside the configuration file.
    pub fn resolve(
        speech: &SpeechConfig,
        profile: Profile,
        config_path: &Path,
    ) -> Result<Self, String> {
        let base = config_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let pick = |kind: ModelKind, locale: Locale, chosen: Option<&str>| {
            let name = chosen.unwrap_or_else(|| catalog::default_for(profile, kind, locale));
            let spec = catalog::find(name).ok_or_else(|| {
                format!("unknown model {name:?}; see `sintra-speech models list`")
            })?;
            if spec.kind != kind || spec.locale.is_some_and(|l| l != locale) {
                return Err(format!(
                    "model {name:?} is not a {} model for {locale:?}",
                    kind.label()
                ));
            }
            Ok(spec)
        };
        let mut stt = Vec::new();
        let mut tts = Vec::new();
        for &locale in &speech.locales {
            stt.push((
                locale,
                pick(ModelKind::Stt, locale, speech.stt.get(locale))?,
            ));
            tts.push((
                locale,
                pick(ModelKind::Tts, locale, speech.tts.get(locale))?,
            ));
        }
        Ok(Self {
            socket: base.join(&speech.socket),
            tcp: speech.tcp,
            models_dir: match &speech.models_dir {
                Some(dir) => base.join(dir),
                None => default_models_dir(),
            },
            default_locale: speech.default_locale,
            vad: pick(ModelKind::Vad, speech.default_locale, None)?,
            stt,
            tts,
            stt_threads: speech.stt_threads.unwrap_or(profile.stt_threads()),
            tts_threads: speech.tts_threads.unwrap_or(profile.tts_threads()),
            max_decoders: profile.max_local_stt_streams(),
            max_streams: 16,
            end_of_turn: speech.end_of_turn_ms as f32 / 1000.0,
            names: DEFAULT_NAMES.iter().map(|n| n.to_string()).collect(),
            name_boost: f32::from(speech.name_boost),
        })
    }

    /// Uses the configured `[voice] names` instead of the defaults.
    pub fn with_names(mut self, names: &[String]) -> Self {
        if !names.is_empty() {
            self.names = names.to_vec();
        }
        self
    }

    /// Every model the settings load, the VAD first.
    pub fn models(&self) -> Vec<&'static ModelSpec> {
        let mut all = vec![self.vad];
        all.extend(self.stt.iter().map(|(_, m)| *m));
        all.extend(self.tts.iter().map(|(_, m)| *m));
        all
    }
}

/// `$XDG_DATA_HOME/sintra/models`, else `~/.local/share/sintra/models`, else
/// `models` in the working directory.
fn default_models_dir() -> PathBuf {
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    match data {
        Some(dir) => dir.join("sintra/models"),
        None => PathBuf::from("models"),
    }
}

#[cfg(test)]
mod tests {
    use super::Settings;
    use sintra_config::Config;
    use std::path::Path;

    const EXAMPLE: &str = include_str!("../../../../configs/sintra.example.toml");

    #[test]
    fn the_example_resolves_to_the_pi4_defaults() {
        let config = Config::from_toml(EXAMPLE).unwrap();
        let path = Path::new("/etc/sintra/sintra.toml");
        let settings = Settings::resolve(&config.speech, config.profile, path).unwrap();
        assert_eq!(settings.socket, Path::new("/etc/sintra/sintra-speech.sock"));
        assert_eq!(settings.models().len(), 5);
        assert_eq!(settings.stt[0].1.name, "zipformer-ru-small");
        assert_eq!(settings.stt_threads, 1);
    }

    #[test]
    fn a_voice_named_for_the_wrong_language_is_refused() {
        let text = EXAMPLE.replace(
            "\n[speech]\n",
            "\n[speech]\ntts = { en = \"piper-ru-dmitri\" }\n",
        );
        let config = Config::from_toml(&text).unwrap();
        assert!(
            Settings::resolve(&config.speech, config.profile, Path::new("sintra.toml")).is_err()
        );
    }
}
