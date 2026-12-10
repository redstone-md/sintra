//! The `/speech/voices` responses and requests.

use serde::{Deserialize, Serialize};
use sintra_config::LocaleModels;
use sintra_shared::Locale;
use sintra_voice::domain::speech::catalog::{Gender, Quality};

/// Progress of a background download.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum DownloadDto {
    /// Not downloading.
    Idle,
    /// Downloading; `progress` is 0-1, then unpacking at 1.
    Running {
        /// Share of the archive received.
        progress: f32,
    },
    /// The last attempt failed.
    Failed {
        /// Why, as the engine said it.
        error: String,
    },
}

/// One voice of the catalog.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VoiceDto {
    /// Catalog name.
    pub name: &'static str,
    /// Language.
    pub locale: Locale,
    /// Speaker name.
    pub speaker: &'static str,
    /// Accent region: RU, US or GB.
    pub region: &'static str,
    /// Speaker's gender.
    pub gender: Gender,
    /// Quality tier.
    pub quality: Quality,
    /// Download size in bytes.
    pub size: u64,
    /// Licence of the voice and its dataset.
    pub licence: &'static str,
    /// Whether the dataset allows commercial use.
    pub commercial: bool,
    /// Installed in the model directory.
    pub installed: bool,
    /// The language's configured voice.
    pub default: bool,
    /// Background download, if any.
    pub download: DownloadDto,
}

/// `GET /api/v1/speech/voices`.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct VoicesDto {
    /// Where voices are installed.
    pub models_dir: String,
    /// Configured voice per language.
    pub defaults: LocaleModels,
    /// Speaking rate in percent.
    pub rate: u16,
    /// Every voice, Russian first.
    pub voices: Vec<VoiceDto>,
}

/// `PUT /api/v1/speech/voices/settings`: the default voices and rate.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct VoiceSettingsRequest {
    /// Voice per language; an unset language keeps the profile default.
    pub defaults: LocaleModels,
    /// Speaking rate in percent, 50-200.
    pub rate: u16,
}

/// `GET /api/v1/speech/voices/{name}/preview` query.
#[derive(Debug, Clone, Deserialize)]
pub struct PreviewQuery {
    /// Speaking rate in percent [default: the configured rate].
    pub rate: Option<u16>,
}
