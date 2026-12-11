//! `sintra-speech say` and `transcribe`: run one engine on a file and report
//! the real-time factor and memory, for checking a board before serving.

use crate::application::engines::Engines;
use crate::application::listener::Listener;
use crate::application::permits::Permits;
use crate::application::voice_bank::VoiceBank;
use crate::domain::catalog::{self, Layout};
use crate::domain::pcm::to_i16;
use crate::domain::settings::Settings;
use crate::infrastructure::memory::rss_mib;
use crate::infrastructure::models::store::ModelStore;
use crate::infrastructure::sherpa::vad::SileroFactory;
use crate::infrastructure::sherpa::{load_recognizer, load_second_pass, voice_bank};
use anyhow::{Context, anyhow, bail};
use sherpa_onnx::{LinearResampler, Wave};
use sintra_shared::Locale;
use sintra_speech_protocol::{FRAME_SAMPLES, SAMPLE_RATE, SpeechToCore};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

/// What `say` speaks and how.
pub struct SayOptions {
    /// Language, unless `voice` names a voice.
    pub locale: Locale,
    /// Catalog name of the voice [default: the language's configured voice].
    pub voice: Option<String>,
    /// Speaking rate [default: `[speech] tts_rate`].
    pub speed: Option<f32>,
    /// ONNX threads [default: from the profile].
    pub threads: Option<usize>,
}

/// Synthesizes `text` into a WAV file.
pub fn say(
    settings: &Settings,
    options: SayOptions,
    text: &str,
    output: &Path,
) -> anyhow::Result<()> {
    let store = ModelStore::new(settings.models_dir.clone());
    let mut locale = options.locale;
    if let Some(name) = &options.voice {
        let spec = catalog::find(name)
            .filter(|s| s.voice().is_some())
            .ok_or_else(|| anyhow!("unknown voice {name:?}; see `sintra-speech voices list`"))?;
        if !store.is_installed(spec) {
            bail!("voice {name} is not installed; run `sintra-speech models download {name}`");
        }
        locale = spec.locale.unwrap_or(locale);
    }
    let threads = options.threads.unwrap_or(settings.tts_threads);
    let before = rss_mib().map_or(0.0, |(rss, _)| rss);
    let bank = voice_bank(settings, &store, threads);
    let voice = bank
        .voice(locale, options.voice.as_deref(), options.speed)
        .map_err(anyhow::Error::msg)?;
    let audio = Arc::new(Mutex::new(Vec::<f32>::new()));
    let sink_audio = audio.clone();
    let started = Instant::now();
    voice
        .speak(
            text,
            Box::new(move |s| {
                sink_audio
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .extend_from_slice(s);
                true
            }),
        )
        .map_err(anyhow::Error::msg)?;
    let elapsed = started.elapsed().as_secs_f64();
    let samples = audio.lock().unwrap_or_else(PoisonError::into_inner).clone();
    let rate = voice.synthesizer.sample_rate();
    if !sherpa_onnx::write(&output.display().to_string(), &samples, rate as i32) {
        bail!("cannot write {}", output.display());
    }
    let seconds = samples.len() as f64 / f64::from(rate);
    println!(
        "{}: {seconds:.2} s of audio at {rate} Hz in {elapsed:.2} s, RTF {:.3} ({threads} threads, {}, speed {:.2})",
        output.display(),
        elapsed / seconds.max(1e-6),
        voice.spec.name,
        voice.speed
    );
    print_memory();
    if let Some((rss, _)) = rss_mib() {
        println!("voice: {:.0} MiB resident", rss - before);
    }
    Ok(())
}

/// Runs a WAV file through the same VAD and recognizer path as `serve`.
pub fn transcribe(
    settings: &Settings,
    locale: Locale,
    threads: Option<usize>,
    wav: &Path,
) -> anyhow::Result<()> {
    let threads = threads.unwrap_or(settings.stt_threads);
    let (engines, models) = local_engines(settings, locale, threads, true)?;
    let pcm = read_16k(wav)?;
    // Trailing silence lets the VAD close the last turn, as a pause would live.
    let padded: Vec<i16> = pcm
        .iter()
        .copied()
        .chain(std::iter::repeat_n(0, SAMPLE_RATE as usize * 2))
        .collect();
    let mut listener = Listener::new(0, engines, Some(locale), true).map_err(anyhow::Error::msg)?;
    let started = Instant::now();
    let mut print = |event: SpeechToCore| {
        if let SpeechToCore::Final { text, info, .. } = event {
            println!(
                "[{:>6} - {:>6} ms] {text}  (decode {} ms, confidence {:.2})",
                info.start_ms, info.end_ms, info.decode_ms, info.confidence
            );
        }
    };
    for frame in padded.chunks(FRAME_SAMPLES) {
        listener.push(frame, &mut print);
    }
    listener.finish(&mut print);
    let elapsed = started.elapsed().as_secs_f64();
    let seconds = pcm.len() as f64 / f64::from(SAMPLE_RATE);
    println!(
        "{seconds:.2} s of audio in {elapsed:.2} s, RTF {:.3} ({threads} threads, {models}, VAD included)",
        elapsed / seconds.max(1e-6)
    );
    print_memory();
    Ok(())
}

/// Loads the VAD and the recognizers of one language the way `serve` does,
/// with the second pass when `second_pass` is set and it is installed.
/// Returns the engines and the model names, for the report.
pub fn local_engines(
    settings: &Settings,
    locale: Locale,
    threads: usize,
    second_pass: bool,
) -> anyhow::Result<(Arc<Engines>, String)> {
    let store = ModelStore::new(settings.models_dir.clone());
    let (_, spec) = settings
        .stt
        .iter()
        .find(|(l, _)| *l == locale)
        .ok_or_else(|| anyhow!("{locale:?} is not in speech.locales"))?;
    let Layout::Single(vad_file) = settings.vad.layout else {
        bail!("{} is not a VAD model", settings.vad.name);
    };
    let permits = Arc::new(Permits::new(1));
    let recognizer = load_recognizer(settings, &store, locale, spec, threads, permits.clone())?;
    let mut passes = HashMap::new();
    let mut models = spec.name.to_string();
    if let Some((_, pass)) = settings.second_pass.iter().find(|(l, _)| *l == locale)
        && second_pass
        && store.is_installed(pass)
    {
        let transcriber = load_second_pass(settings, &store, locale, pass, permits)?;
        passes.insert(locale, Arc::new(transcriber) as _);
        models = format!("{models} + {}", pass.name);
    }
    let engines = Engines {
        vad: Arc::new(SileroFactory::new(
            store.dir(settings.vad).join(vad_file),
            settings.end_of_turn,
        )),
        stt: HashMap::from([(locale, Arc::new(recognizer) as _)]),
        second_pass: passes,
        tts: VoiceBank::none(locale),
        default_locale: locale,
        max_streams: 1,
    };
    Ok((Arc::new(engines), models))
}

/// Reads a mono WAV file as 16 kHz PCM, resampling when needed.
pub fn read_16k(path: &Path) -> anyhow::Result<Vec<i16>> {
    let wave = Wave::read(&path.display().to_string())
        .with_context(|| format!("cannot read {} as a WAV file", path.display()))?;
    let rate = wave.sample_rate();
    if rate == SAMPLE_RATE as i32 {
        return Ok(to_i16(wave.samples()));
    }
    let resampler = LinearResampler::create(rate, SAMPLE_RATE as i32)
        .ok_or_else(|| anyhow!("cannot resample from {rate} Hz"))?;
    Ok(to_i16(&resampler.resample(wave.samples(), true)))
}

fn print_memory() {
    if let Some((rss, peak)) = rss_mib() {
        println!("memory: {rss:.0} MiB resident, {peak:.0} MiB peak");
    }
}
