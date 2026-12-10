//! Loads the streaming and second-pass recognizers, biased toward the
//! assistant's name unless `speech.name_boost` is 0.

use crate::application::permits::Permits;
use crate::domain::catalog::{Layout, ModelSpec};
use crate::domain::settings::Settings;
use crate::infrastructure::models::store::ModelStore;
use crate::infrastructure::sherpa::hotwords::{self, Hotwords};
use crate::infrastructure::sherpa::offline::OfflineTranscriber;
use crate::infrastructure::sherpa::stt::ZipformerRecognizer;
use sintra_shared::Locale;
use std::sync::Arc;

/// Loads one streaming recognizer.
pub fn load_recognizer(
    settings: &Settings,
    store: &ModelStore,
    locale: Locale,
    spec: &ModelSpec,
    threads: usize,
    permits: Arc<Permits>,
) -> anyhow::Result<ZipformerRecognizer> {
    let Layout::Transducer(files) = &spec.layout else {
        anyhow::bail!("{} is not a streaming transducer", spec.name);
    };
    let hotwords = name_hotwords(settings, store, locale, spec, files.tokens)?;
    ZipformerRecognizer::load(
        &store.dir(spec),
        files,
        threads,
        hotwords.as_ref().map(|h| (h, settings.name_boost)),
        permits,
    )
    .map_err(anyhow::Error::msg)
}

/// Loads one second-pass recognizer.
pub fn load_second_pass(
    settings: &Settings,
    store: &ModelStore,
    locale: Locale,
    spec: &ModelSpec,
    permits: Arc<Permits>,
) -> anyhow::Result<OfflineTranscriber> {
    let Layout::Offline(files) = &spec.layout else {
        anyhow::bail!("{} is not an offline transducer", spec.name);
    };
    let hotwords = name_hotwords(settings, store, locale, spec, files.transducer.tokens)?;
    let boost = settings.second_pass_boost(files.name_boost);
    OfflineTranscriber::load(
        &store.dir(spec),
        files,
        settings.stt_threads,
        hotwords.as_ref().map(|h| (h, boost)),
        permits,
    )
    .map_err(anyhow::Error::msg)
}

fn name_hotwords(
    settings: &Settings,
    store: &ModelStore,
    locale: Locale,
    spec: &ModelSpec,
    tokens: &str,
) -> anyhow::Result<Option<Hotwords>> {
    if settings.name_boost <= 0.0 {
        return Ok(None);
    }
    Ok(hotwords::prepare(
        &store.dir(spec).join(tokens),
        &settings.names,
        locale,
        &store.root().join(".cache"),
        spec.name,
    )?)
}
