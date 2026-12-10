//! Voice choices of people and rooms, kept in the [`StateStore`] so they
//! survive a restart.

use crate::domain::report::VoiceReport;
use crate::domain::voice_choice::{
    SPEED_STEP, VoiceChange, VoicePreference, VoiceStyle, VoiceWish,
};
use sintra_shared::{DomainError, Locale, StateStore};
use sintra_speech_protocol::catalog::{self, Gender, ModelSpec};
use sintra_speech_protocol::{MAX_SPEED, MIN_SPEED};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::{OnceCell, RwLock};

/// What the preferences need from `[speech]`.
#[derive(Debug, Clone)]
pub struct SpeechDefaults {
    /// Configured voice per language.
    pub voices: HashMap<Locale, String>,
    /// Configured speaking rate as a factor of normal.
    pub speed: f32,
    /// Where models are installed, to refuse a voice that is not; `None`
    /// when the engine runs on another machine and only it can tell.
    pub models_dir: Option<PathBuf>,
}

/// Choices by key: `person:<channel>:<user>` or `room:<channel>:<room>`.
pub struct VoicePreferences {
    store: Option<Arc<dyn StateStore>>,
    defaults: SpeechDefaults,
    saved: OnceCell<RwLock<HashMap<String, VoicePreference>>>,
}

impl VoicePreferences {
    /// The state scope of voice choices.
    pub const SCOPE: &str = "voice_pref";

    /// Preferences over `store`; without one they last until a restart.
    pub fn new(store: Option<Arc<dyn StateStore>>, defaults: SpeechDefaults) -> Self {
        Self {
            store,
            defaults,
            saved: OnceCell::new(),
        }
    }

    /// The key of a person's choice.
    pub fn person_key(channel: &str, user: &str) -> String {
        format!("person:{channel}:{user}")
    }

    /// The key of a room's choice.
    pub fn room_key(channel: &str, room: &str) -> String {
        format!("room:{channel}:{room}")
    }

    /// The configured speaking rate, for a reply nobody chose a speed for.
    pub fn default_speed(&self) -> f32 {
        self.defaults.speed
    }

    /// What to ask the engine for when answering `person` in `room`.
    pub async fn style(&self, locale: Locale, person: &str, room: &str) -> VoiceStyle {
        let saved = self.saved().await.read().await;
        VoiceStyle::resolve(locale, saved.get(person), saved.get(room))
    }

    /// Applies a change to the choice under `key`; `locale` is the language
    /// the requester speaks, which a gender or a speed applies to.
    pub async fn change(
        &self,
        key: &str,
        locale: Locale,
        change: &VoiceChange,
    ) -> Result<VoiceReport, DomainError> {
        let mut saved = self.saved().await.write().await;
        let mut choice = saved.get(key).cloned().unwrap_or_default();
        let report = match change {
            VoiceChange::Use(wish) => {
                let current = choice.voices.get(&locale).map(String::as_str);
                let spec = self.pick(wish, locale, current)?;
                let speaker = spec.voice().map_or(spec.name, |v| v.speaker);
                let language = spec.locale.unwrap_or(locale);
                choice.voices.insert(language, spec.name.to_string());
                VoiceReport::Voice(speaker.to_string())
            }
            VoiceChange::Faster | VoiceChange::Slower => {
                let now = choice.speed.unwrap_or(self.defaults.speed);
                let next = if *change == VoiceChange::Faster {
                    now * SPEED_STEP
                } else {
                    now / SPEED_STEP
                };
                let next = next.clamp(MIN_SPEED, MAX_SPEED);
                choice.speed = Some(next);
                VoiceReport::Speed((next * 100.0).round() as u16)
            }
            VoiceChange::NormalSpeed => {
                choice.speed = None;
                VoiceReport::Speed((self.defaults.speed * 100.0).round() as u16)
            }
            VoiceChange::Reset => {
                choice = VoicePreference::default();
                VoiceReport::VoiceReset
            }
        };
        self.persist(key, &choice).await;
        if choice.is_empty() {
            saved.remove(key);
        } else {
            saved.insert(key.to_string(), choice);
        }
        Ok(report)
    }

    /// The voices of a language, installed ones marked, one line each.
    pub fn list(&self, locale: Locale) -> VoiceReport {
        let ru = locale == Locale::Ru;
        let lines = catalog::voices(locale)
            .filter_map(|spec| {
                let voice = spec.voice()?;
                let gender = match (voice.gender, ru) {
                    (Gender::Female, true) => "женский",
                    (Gender::Female, false) => "female",
                    (Gender::Male, true) => "мужской",
                    (Gender::Male, false) => "male",
                };
                let state = match (self.installed(spec), ru) {
                    (true, _) => "",
                    (false, true) => ", не установлен",
                    (false, false) => ", not installed",
                };
                Some(format!(
                    "{} ({gender}, {}{state})",
                    voice.speaker, voice.region
                ))
            })
            .collect();
        VoiceReport::Voices(lines)
    }

    /// The voice a wish names. A gender picks the first installed voice of
    /// that gender after the current one, so asking again moves on.
    fn pick(
        &self,
        wish: &VoiceWish,
        locale: Locale,
        current: Option<&str>,
    ) -> Result<&'static ModelSpec, DomainError> {
        let say = |en: String, ru: String| {
            DomainError::invalid(if locale == Locale::Ru { ru } else { en })
        };
        let gender = match wish {
            VoiceWish::Named(name) => {
                let spec = catalog::voice_named(name, None).ok_or_else(|| {
                    say(
                        format!("I don't know the voice {name}."),
                        format!("Не знаю голос {name}."),
                    )
                })?;
                if !self.installed(spec) {
                    let speaker = spec.voice().map_or(spec.name, |v| v.speaker);
                    return Err(say(
                        format!(
                            "The voice {speaker} is not installed: download it in the dashboard or with `sintra-speech models download {}`.",
                            spec.name
                        ),
                        format!(
                            "Голос {speaker} не установлен: скачайте его в панели управления или командой `sintra-speech models download {}`.",
                            spec.name
                        ),
                    ));
                }
                return Ok(spec);
            }
            VoiceWish::Female => Gender::Female,
            VoiceWish::Male => Gender::Male,
        };
        let current = current.or_else(|| self.defaults.voices.get(&locale).map(String::as_str));
        let candidates: Vec<_> = catalog::voices(locale)
            .filter(|s| s.voice().is_some_and(|v| v.gender == gender) && self.installed(s))
            .collect();
        let after = candidates
            .iter()
            .position(|s| Some(s.name) == current)
            .map_or(0, |i| i + 1);
        candidates
            .get(after % candidates.len().max(1))
            .copied()
            .ok_or_else(|| {
                let (en, ru) = match gender {
                    Gender::Female => ("female", "женского"),
                    Gender::Male => ("male", "мужского"),
                };
                say(
                    format!("No {en} voice is installed for this language."),
                    format!("Для этого языка не установлено ни одного {ru} голоса."),
                )
            })
    }

    fn installed(&self, spec: &ModelSpec) -> bool {
        self.defaults
            .models_dir
            .as_deref()
            .is_none_or(|dir| spec.installed_in(dir))
    }

    async fn persist(&self, key: &str, choice: &VoicePreference) {
        let Some(store) = &self.store else {
            return;
        };
        let result = if choice.is_empty() {
            store.remove(Self::SCOPE, key).await
        } else {
            match serde_json::to_string(choice) {
                Ok(json) => store.save(Self::SCOPE, key, json).await,
                Err(error) => Err(DomainError::invalid(error.to_string())),
            }
        };
        if let Err(error) = result {
            tracing::warn!(error = %error.message(), "cannot save a voice choice");
        }
    }

    /// Reads the saved choices once, on first use.
    async fn saved(&self) -> &RwLock<HashMap<String, VoicePreference>> {
        self.saved
            .get_or_init(|| async {
                let Some(store) = &self.store else {
                    return RwLock::default();
                };
                let saved = store.load(Self::SCOPE, None).await.unwrap_or_else(|error| {
                    tracing::warn!(error = %error.message(), "cannot read voice choices");
                    Vec::new()
                });
                let choices = saved
                    .into_iter()
                    .filter_map(|s| Some((s.key, serde_json::from_str(&s.value).ok()?)))
                    .collect();
                RwLock::new(choices)
            })
            .await
    }
}

#[cfg(test)]
#[path = "voice_prefs_tests.rs"]
mod tests;
