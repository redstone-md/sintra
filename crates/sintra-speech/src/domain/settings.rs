//! The `[speech]` section resolved against the profile and the model catalog.

use crate::domain::catalog::{self, ModelKind, ModelSpec};
use sintra_config::{Host, Profile, SpeechConfig};
use sintra_shared::Locale;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

/// The name as each recognizer should hear it, when `[voice] names` is unset.
const DEFAULT_NAMES: &[&str] = &["синтра", "sintra"];

/// How voices sound unless a request says otherwise.
#[derive(Debug, Clone, Copy)]
pub struct VoiceDefaults {
    /// Speaking rate as a factor of normal.
    pub speed: f32,
    /// Apply each voice's measured gain.
    pub normalize: bool,
    /// Memory for loaded voices, in MB.
    pub memory_mb: u32,
}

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
    /// Second-pass recognizer per language, empty when the second pass is off.
    pub second_pass: Vec<(Locale, &'static ModelSpec)>,
    /// `speech.second_pass` was set: a missing second-pass model is an
    /// error rather than a warning.
    pub second_pass_required: bool,
    /// Default voice per loaded language.
    pub tts: Vec<(Locale, &'static ModelSpec)>,
    /// Stress and ё models for Russian text, when Russian is loaded and
    /// `speech.tts_stress` is on.
    pub stress: Option<&'static ModelSpec>,
    /// The profile in effect, `auto` resolved.
    pub profile: Profile,
    /// Speed, loudness and memory of the voices.
    pub voices: VoiceDefaults,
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
    /// Where `serve` records each stream's audio for diagnosis, when set.
    pub capture_dir: Option<PathBuf>,
}

impl Settings {
    /// Resolves the `[speech]` section of the configuration at `config_path`.
    /// Relative paths are taken beside the configuration file.
    pub fn resolve(
        speech: &SpeechConfig,
        profile: Profile,
        config_path: &Path,
    ) -> Result<Self, String> {
        let requested = profile;
        let profile = profile.resolve();
        if requested == Profile::Auto {
            let host = Host::current();
            tracing::info!(
                profile = ?profile,
                arch = host.arch,
                cores = host.cores,
                memory_mb = host.memory_mb,
                board = host.board.as_deref().unwrap_or("-"),
                "profile auto-detected"
            );
        }
        let base = config_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let pick = |kind: ModelKind, locale: Locale, chosen: Option<&str>| {
            let name = chosen.unwrap_or_else(|| catalog::default_for(kind, locale, profile));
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
        let mut second_pass = Vec::new();
        let mut tts = Vec::new();
        let second = speech.second_pass.unwrap_or(profile.second_pass());
        for &locale in &speech.locales {
            stt.push((
                locale,
                pick(ModelKind::Stt, locale, speech.stt.get(locale))?,
            ));
            if second {
                let chosen = speech.second_pass_stt.get(locale);
                second_pass.push((locale, pick(ModelKind::SecondPass, locale, chosen)?));
            }
            // A voice dropped from the catalog (docs/speech.md#voices) must
            // not stop the engine from starting: the default speaks instead.
            let voice = speech.tts.get(locale).filter(|name| {
                let known = catalog::find(name).is_some();
                if !known {
                    tracing::warn!(
                        voice = name,
                        ?locale,
                        "unknown voice in speech.tts; using the default"
                    );
                }
                known
            });
            tts.push((locale, pick(ModelKind::Tts, locale, voice)?));
        }
        Ok(Self {
            socket: base.join(&speech.socket),
            tcp: speech.tcp,
            models_dir: speech.models_dir(config_path),
            default_locale: speech.default_locale,
            vad: pick(ModelKind::Vad, speech.default_locale, None)?,
            stt,
            second_pass,
            second_pass_required: speech.second_pass == Some(true),
            stress: if speech.tts_stress && speech.locales.contains(&Locale::Ru) {
                Some(pick(ModelKind::Stress, Locale::Ru, None)?)
            } else {
                None
            },
            tts,
            profile,
            voices: VoiceDefaults {
                speed: speech.tts_speed(),
                normalize: speech.tts_normalize,
                memory_mb: speech.tts_memory_mb.unwrap_or(profile.tts_memory_mb()),
            },
            stt_threads: speech.stt_threads.unwrap_or(profile.stt_threads()),
            tts_threads: speech.tts_threads.unwrap_or(profile.tts_threads()),
            max_decoders: profile.max_local_stt_streams(),
            max_streams: 16,
            end_of_turn: speech.end_of_turn_ms as f32 / 1000.0,
            names: DEFAULT_NAMES.iter().map(|n| n.to_string()).collect(),
            name_boost: f32::from(speech.name_boost),
            capture_dir: speech.capture_dir.as_ref().map(|d| base.join(d)),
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
        for (_, spec) in self.stt.iter().chain(&self.second_pass).chain(&self.tts) {
            all.push(spec);
        }
        all.extend(self.stress);
        all
    }

    /// Hotword bias per token for a second-pass model: its catalog value
    /// scaled by `speech.name_boost` relative to the default.
    pub fn second_pass_boost(&self, model_boost: f32) -> f32 {
        model_boost * self.name_boost / f32::from(SpeechConfig::DEFAULT_NAME_BOOST)
    }
}

#[cfg(test)]
mod tests {
    use super::Settings;
    use sintra_config::Config;
    use std::path::Path;

    const EXAMPLE: &str = include_str!("../../../../configs/sintra.example.toml");

    #[test]
    fn the_pi4_profile_resolves_to_the_small_models() {
        let text = EXAMPLE.replace("profile = \"auto\"", "profile = \"pi4\"");
        let config = Config::from_toml(&text).unwrap();
        let path = Path::new("/etc/sintra/sintra.toml");
        let settings = Settings::resolve(&config.speech, config.profile, path).unwrap();
        assert_eq!(settings.socket, Path::new("/etc/sintra/sintra-speech.sock"));
        assert_eq!(settings.models().len(), 6);
        assert_eq!(settings.stt[0].1.name, "zipformer-ru-small");
        assert_eq!(settings.stt_threads, 1);
        assert!(settings.second_pass.is_empty());
    }

    #[test]
    fn the_server_profile_takes_the_accurate_models_and_the_second_pass() {
        let text = EXAMPLE.replace("profile = \"auto\"", "profile = \"server\"");
        let config = Config::from_toml(&text).unwrap();
        assert_eq!(config.profile, sintra_config::Profile::Server);
        let settings =
            Settings::resolve(&config.speech, config.profile, Path::new("s.toml")).unwrap();
        let names: Vec<_> = settings.models().iter().map(|m| m.name).collect();
        assert!(names.contains(&"gigaam-v3-ru") && names.contains(&"parakeet-tdt-0.6b-v3"));
        assert_eq!(settings.tts[0].1.name, "supertonic-ru-f3");
        assert_eq!(settings.max_decoders, 16);
    }

    #[test]
    fn a_voice_removed_from_the_catalog_falls_back_to_the_default() {
        let text = EXAMPLE
            .replace("profile = \"auto\"", "profile = \"pi4\"")
            .replace(
                "\n[speech]\n",
                "\n[speech]\ntts = { en = \"piper-en-norman\" }\n",
            );
        let config = Config::from_toml(&text).unwrap();
        let settings =
            Settings::resolve(&config.speech, config.profile, Path::new("s.toml")).unwrap();
        assert_eq!(settings.tts[1].1.name, "piper-en-kristin");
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
