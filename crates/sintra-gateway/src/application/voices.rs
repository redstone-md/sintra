//! `/speech/voices` use cases: the catalog with install state, background
//! downloads, previews and the default voice per language.

use crate::domain::error::GatewayError;
use crate::domain::voices::{DownloadDto, VoiceDto, VoiceSettingsRequest, VoicesDto};
use crate::infrastructure::engine_cli::EngineCli;
use sintra_config::{ConfigStore, Profile, SpeechConfig};
use sintra_shared::Locale;
use sintra_voice::domain::speech::catalog::{self, ModelKind, ModelSpec};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};
use tokio::sync::Semaphore;

/// A download the gateway started.
#[derive(Debug, Clone)]
enum Job {
    Running,
    Failed(String),
}

type Jobs = Arc<Mutex<HashMap<&'static str, Job>>>;

/// Voices for the dashboard.
pub struct VoiceService {
    store: Arc<ConfigStore>,
    engine: EngineCli,
    jobs: Jobs,
    /// One preview at a time: each loads a voice into memory.
    previews: Semaphore,
}

impl VoiceService {
    /// A service over the live configuration and the engine executable.
    pub fn new(store: Arc<ConfigStore>, engine: EngineCli) -> Self {
        Self {
            store,
            engine,
            jobs: Arc::default(),
            previews: Semaphore::new(1),
        }
    }

    /// Every voice with its install and download state.
    pub fn list(&self) -> VoicesDto {
        let config = self.store.get();
        let speech = &config.speech;
        let models_dir = self.models_dir(speech);
        let jobs = self
            .jobs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let voices = [Locale::Ru, Locale::En]
            .into_iter()
            .flat_map(catalog::voices)
            .filter_map(|spec| {
                let info = spec.voice()?;
                let locale = spec.locale?;
                Some(VoiceDto {
                    name: spec.name,
                    locale,
                    speaker: info.speaker,
                    region: info.region,
                    gender: info.gender,
                    quality: info.quality,
                    size: spec.size,
                    licence: spec.licence,
                    commercial: info.commercial,
                    installed: spec.installed_in(&models_dir),
                    default: default_voice(speech, config.profile, locale) == spec.name,
                    download: download_state(jobs.get(spec.name), spec, &models_dir),
                })
            })
            .collect();
        VoicesDto {
            models_dir: models_dir.display().to_string(),
            defaults: speech.tts.clone(),
            rate: speech.tts_rate,
            voices,
        }
    }

    /// Starts downloading a voice in the background; a running download of
    /// the same voice is left alone.
    pub fn download(&self, name: &str) -> Result<(), GatewayError> {
        let spec = voice(name)?;
        {
            let mut jobs = self.jobs.lock().unwrap_or_else(PoisonError::into_inner);
            if matches!(jobs.get(spec.name), Some(Job::Running)) {
                return Ok(());
            }
            jobs.insert(spec.name, Job::Running);
        }
        let (engine, jobs) = (self.engine.clone(), self.jobs.clone());
        tokio::spawn(async move {
            let result = engine.download(spec.name).await;
            let mut jobs = jobs.lock().unwrap_or_else(PoisonError::into_inner);
            match result {
                Ok(()) => {
                    tracing::info!(voice = spec.name, "voice downloaded from the dashboard");
                    jobs.remove(spec.name);
                }
                Err(error) => {
                    tracing::warn!(voice = spec.name, %error, "voice download failed");
                    jobs.insert(spec.name, Job::Failed(error));
                }
            }
        });
        Ok(())
    }

    /// A WAV file of the voice saying the sample sentence of its language.
    pub async fn preview(&self, name: &str, rate: Option<u16>) -> Result<Vec<u8>, GatewayError> {
        let spec = voice(name)?;
        let config = self.store.get();
        if !spec.installed_in(&self.models_dir(&config.speech)) {
            return Err(GatewayError::Speech(format!("{name} is not installed")));
        }
        let rate = rate.unwrap_or(config.speech.tts_rate);
        if !SpeechConfig::TTS_RATES.contains(&rate) {
            return Err(GatewayError::InvalidConfig("rate must be 50-200".into()));
        }
        let locale = spec.locale.unwrap_or(Locale::En);
        let _turn = self
            .previews
            .acquire()
            .await
            .map_err(|e| GatewayError::Speech(e.to_string()))?;
        self.engine
            .say(
                spec.name,
                f32::from(rate) / 100.0,
                catalog::sample_text(locale),
            )
            .await
            .map_err(GatewayError::Speech)
    }

    /// Saves the default voice per language and the speaking rate. The
    /// engine reads them at its next start; people's choices are untouched.
    pub fn update(&self, request: VoiceSettingsRequest) -> Result<VoicesDto, GatewayError> {
        let mut config = (*self.store.get()).clone();
        for locale in [Locale::Ru, Locale::En] {
            let name = request.defaults.get(locale).map(str::to_owned);
            if let Some(name) = &name {
                let spec = voice(name)?;
                if spec.locale != Some(locale) {
                    return Err(GatewayError::InvalidConfig(format!(
                        "{name} does not speak {locale:?}"
                    )));
                }
            }
            config.speech.tts.set(locale, name);
        }
        config.speech.tts_rate = request.rate;
        self.store
            .replace(config)
            .map_err(|e| GatewayError::InvalidConfig(e.to_string()))?;
        Ok(self.list())
    }

    fn models_dir(&self, speech: &SpeechConfig) -> PathBuf {
        speech.models_dir(self.store.path())
    }
}

/// A catalog voice by name.
fn voice(name: &str) -> Result<&'static ModelSpec, GatewayError> {
    catalog::find(name)
        .filter(|s| s.kind == ModelKind::Tts)
        .ok_or_else(|| GatewayError::UnknownVoice(name.to_string()))
}

/// The configured voice of a language, or the profile's default.
fn default_voice(speech: &SpeechConfig, profile: Profile, locale: Locale) -> &str {
    speech
        .tts
        .get(locale)
        .unwrap_or_else(|| catalog::default_for(ModelKind::Tts, locale, profile.resolve()))
}

/// A running download's progress is the size of its partial file, which the
/// engine writes into `.staging/` before checking and unpacking it.
fn download_state(
    job: Option<&Job>,
    spec: &ModelSpec,
    models_dir: &std::path::Path,
) -> DownloadDto {
    match job {
        None => DownloadDto::Idle,
        Some(Job::Failed(error)) => DownloadDto::Failed {
            error: error.clone(),
        },
        Some(Job::Running) => {
            let part = models_dir
                .join(".staging")
                .join(format!("{}.part", spec.name));
            let received = std::fs::metadata(part).map_or(0, |m| m.len());
            DownloadDto::Running {
                progress: (received as f32 / spec.size.max(1) as f32).min(1.0),
            }
        }
    }
}
