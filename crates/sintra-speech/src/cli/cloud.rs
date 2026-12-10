//! `sintra-speech cloud`: sends a WAV file to the `[speech.nvidia]` endpoint,
//! to check the key and measure the round trip before turning it on.

use crate::application::final_pass::FinalPass;
use crate::domain::final_recognizer::FinalRecognizer;
use crate::infrastructure::nvidia::{self, NvidiaWhisper};
use sintra_config::{CloudLanguage, Config, NvidiaSttConfig, SecretStore, SpeechConfig};
use sintra_shared::Locale;
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

/// The configured final pass; `None` for local finals or a missing file.
/// Must be called inside a Tokio runtime.
pub fn final_pass(config_path: &Path) -> anyhow::Result<Option<Arc<FinalPass>>> {
    if !config_path.exists() {
        return Ok(None);
    }
    let config = Config::load(config_path)?;
    nvidia::final_pass(&config.speech, config_path)
}

/// Recognizes `wav` `repeat` times and prints each text and round trip.
/// Runs whatever `final_recognizer` is set to: running it is the consent.
pub fn run(config_path: &Path, locale: Locale, repeat: u32, wav: &Path) -> anyhow::Result<()> {
    let speech = if config_path.exists() {
        Config::load(config_path)?.speech
    } else {
        SpeechConfig::default()
    };
    let key = SecretStore::load(&SecretStore::beside(config_path))?.get(NvidiaSttConfig::KEY_NAME);
    if key.is_none() {
        anyhow::bail!(
            "{} is not set in the environment or the secrets file",
            NvidiaSttConfig::KEY_NAME
        );
    }
    let pcm = super::bench::read_16k(wav)?;
    let language = match speech.nvidia.language {
        CloudLanguage::Locale => Some(locale),
        CloudLanguage::Multi => None,
    };
    println!(
        "{:.1} s of audio to {}",
        pcm.len() as f32 / 16_000.0,
        speech.nvidia.endpoint()
    );
    super::runtime()?.block_on(async {
        let whisper = NvidiaWhisper::new(&speech.nvidia, key)?;
        for _ in 0..repeat.max(1) {
            let started = Instant::now();
            let result = whisper.recognize(&pcm, language).await;
            let ms = started.elapsed().as_millis();
            match result {
                Ok(text) => println!("{ms} ms: {text}"),
                Err(failure) => println!("{ms} ms: failed: {failure}"),
            }
        }
        Ok(())
    })
}
