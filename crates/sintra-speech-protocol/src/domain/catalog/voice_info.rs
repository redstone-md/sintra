//! What people need to know to pick a voice.

use serde::Serialize;

/// Grammatical gender of a voice, for "switch to the male voice".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Gender {
    /// Female speaker.
    Female,
    /// Male speaker.
    Male,
}

/// Quality tier: Piper `low` voices are 16 kHz, `medium` 22.05 kHz with a
/// small network, `high` a larger network (Piper `high`) or a 44.1 kHz
/// flow-matching model (Supertonic).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Quality {
    /// 16 kHz, smaller network.
    Low,
    /// 22.05 kHz.
    Medium,
    /// Larger network; four to five times the compute of `medium`.
    High,
}

/// What a voice sounds like and what it costs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct VoiceInfo {
    /// Speaker name as people say it, such as "Irina".
    pub speaker: &'static str,
    /// Accent region: `RU`, `US` or `GB`.
    pub region: &'static str,
    /// Speaker's gender.
    pub gender: Gender,
    /// Quality tier.
    pub quality: Quality,
    /// Lower-case spoken forms of the name, Russian cases included, that
    /// select the voice in a phrase.
    pub aliases: &'static [&'static str],
    /// Whether the training data's licence allows commercial use.
    pub commercial: bool,
    /// Gain that brings the voice to the common loudness, in dB.
    pub gain_db: f32,
    /// Resident memory the loaded voice adds to the engine, in MB.
    pub rss_mb: u32,
}
