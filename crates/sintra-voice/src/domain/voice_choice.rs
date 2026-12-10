//! Who speaks a reply: a person's or a room's chosen voice and speed.

use super::expressive::Prosody;
use serde::{Deserialize, Serialize};
use sintra_shared::Locale;
use sintra_speech_protocol::catalog;
use std::collections::HashMap;

/// Factor one "faster" or "slower" changes the speaking rate by.
pub const SPEED_STEP: f32 = 1.25;

/// A voice someone asked for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoiceWish {
    /// A catalog voice, such as `piper-ru-irina`.
    Named(String),
    /// Any female voice of the language.
    Female,
    /// Any male voice of the language.
    Male,
}

/// A change to how Sintra speaks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum VoiceChange {
    /// Use another voice.
    Use(VoiceWish),
    /// Speak faster by [`SPEED_STEP`].
    Faster,
    /// Speak slower by [`SPEED_STEP`].
    Slower,
    /// Back to the configured rate.
    NormalSpeed,
    /// Back to the configured voice and rate.
    Reset,
}

impl VoiceChange {
    /// The change a typed `/voice` argument or a tool argument names: a
    /// voice (catalog name or speaker), `female`, `male`, `faster`,
    /// `slower`, `normal` or `reset`.
    pub fn from_argument(argument: &str) -> Option<Self> {
        let argument = argument.trim().to_lowercase();
        Some(match argument.as_str() {
            "female" | "женский" => Self::Use(VoiceWish::Female),
            "male" | "мужской" => Self::Use(VoiceWish::Male),
            "faster" | "быстрее" => Self::Faster,
            "slower" | "медленнее" => Self::Slower,
            "normal" | "обычно" => Self::NormalSpeed,
            "reset" | "default" | "сброс" => Self::Reset,
            name => Self::Use(VoiceWish::Named(
                catalog::voice_named(name, None)?.name.to_string(),
            )),
        })
    }
}

/// A saved choice of a person or a room. Voices are per language: a
/// Russian voice cannot read English.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct VoicePreference {
    /// Catalog voice per language.
    #[serde(default)]
    pub voices: HashMap<Locale, String>,
    /// Speaking rate as a factor of normal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed: Option<f32>,
}

impl VoicePreference {
    /// Whether nothing is chosen.
    pub fn is_empty(&self) -> bool {
        self.voices.is_empty() && self.speed.is_none()
    }
}

/// What the engine is asked for; `None` leaves it to `[speech]`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct VoiceStyle {
    /// Catalog voice.
    pub voice: Option<String>,
    /// Speaking rate.
    pub speed: Option<f32>,
}

impl VoiceStyle {
    /// The style for a reply in `locale`: the person's choice first, then
    /// the room's; what neither chose stays with the configured default,
    /// which the engine applies, as it does for a voice that is not installed.
    pub fn resolve(
        locale: Locale,
        person: Option<&VoicePreference>,
        room: Option<&VoicePreference>,
    ) -> Self {
        let layers = [person, room];
        Self {
            voice: layers
                .iter()
                .flatten()
                .find_map(|p| p.voices.get(&locale).cloned()),
            speed: layers.iter().flatten().find_map(|p| p.speed),
        }
    }

    /// This style at the pace `prosody` asks for; `default_speed` stands in
    /// for a speed nobody chose.
    pub fn expressed(&self, prosody: &Prosody, default_speed: f32) -> Self {
        if prosody.speed == 1.0 && prosody.pitch == 0.0 {
            return self.clone();
        }
        Self {
            voice: self.voice.clone(),
            speed: Some(prosody.engine_speed(self.speed.unwrap_or(default_speed))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{VoicePreference, VoiceStyle};
    use sintra_shared::Locale;

    fn choice(voice: Option<&str>, speed: Option<f32>) -> VoicePreference {
        VoicePreference {
            voices: voice
                .map(|v| (Locale::Ru, v.to_string()))
                .into_iter()
                .collect(),
            speed,
        }
    }

    #[test]
    fn the_person_wins_over_the_room_and_the_rest_is_left_to_the_default() {
        let person = choice(Some("piper-ru-irina"), None);
        let room = choice(Some("piper-ru-denis"), Some(1.25));
        let both = VoiceStyle::resolve(Locale::Ru, Some(&person), Some(&room));
        assert_eq!(both.voice.as_deref(), Some("piper-ru-irina"));
        assert_eq!(both.speed, Some(1.25), "speed comes from the room");
        let room_only = VoiceStyle::resolve(Locale::Ru, None, Some(&room));
        assert_eq!(room_only.voice.as_deref(), Some("piper-ru-denis"));
        // No English choice anywhere: the engine's locale default speaks.
        let english = VoiceStyle::resolve(Locale::En, Some(&person), Some(&room));
        assert_eq!(english.voice, None);
        assert_eq!(
            VoiceStyle::resolve(Locale::Ru, None, None),
            VoiceStyle::default()
        );
    }
}
