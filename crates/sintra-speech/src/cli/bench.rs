//! `sintra-speech say` and `transcribe`: run one engine on a file and report
//! the real-time factor and memory, for checking a board before serving.

use crate::application::engines::Engines;
use crate::application::listener::Listener;
use crate::application::permits::Permits;
use crate::domain::catalog::Layout;
use crate::domain::pcm::to_i16;
use crate::domain::ports::Synthesizer;
use crate::domain::settings::Settings;
use crate::infrastructure::memory::rss_mib;
use crate::infrastructure::models::store::ModelStore;
use crate::infrastructure::sherpa::stt::ZipformerRecognizer;
use crate::infrastructure::sherpa::tts::PiperVoice;
use crate::infrastructure::sherpa::vad::SileroFactory;
use anyhow::{Context, anyhow, bail};
use sherpa_onnx::{LinearResampler, Wave};
use sintra_shared::Locale;
use sintra_speech_protocol::{FRAME_SAMPLES, SAMPLE_RATE, SpeechToCore};
use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

/// Synthesizes `text` into a WAV file.
pub fn say(
    settings: &Settings,
    locale: Locale,
    threads: Option<usize>,
    text: &str,
    output: &Path,
) -> anyhow::Result<()> {
    let store = ModelStore::new(settings.models_dir.clone());
    let (_, spec) = settings
        .tts
        .iter()
        .find(|(l, _)| *l == locale)
        .ok_or_else(|| anyhow!("{locale:?} is not in speech.locales"))?;
    let Layout::Voice(files) = &spec.layout else {
        bail!("{} is not a voice", spec.name);
    };
    let threads = threads.unwrap_or(settings.tts_threads);
    let voice = PiperVoice::load(&store.dir(spec), files, threads).map_err(anyhow::Error::msg)?;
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
    let rate = voice.sample_rate();
    if !sherpa_onnx::write(&output.display().to_string(), &samples, rate as i32) {
        bail!("cannot write {}", output.display());
    }
    let seconds = samples.len() as f64 / f64::from(rate);
    println!(
        "{}: {seconds:.2} s of audio at {rate} Hz in {elapsed:.2} s, RTF {:.3} ({threads} threads, {})",
        output.display(),
        elapsed / seconds.max(1e-6),
        spec.name
    );
    print_memory();
    Ok(())
}

/// Runs a WAV file through the same VAD and recognizer path as `serve`.
pub fn transcribe(
    settings: &Settings,
    locale: Locale,
    threads: Option<usize>,
    wav: &Path,
) -> anyhow::Result<()> {
    let store = ModelStore::new(settings.models_dir.clone());
    let (_, spec) = settings
        .stt
        .iter()
        .find(|(l, _)| *l == locale)
        .ok_or_else(|| anyhow!("{locale:?} is not in speech.locales"))?;
    let Layout::Transducer(files) = &spec.layout else {
        bail!("{} is not a transducer", spec.name);
    };
    let Layout::Single(vad_file) = settings.vad.layout else {
        bail!("{} is not a VAD model", settings.vad.name);
    };
    let threads = threads.unwrap_or(settings.stt_threads);
    let recognizer =
        ZipformerRecognizer::load(&store.dir(spec), files, threads, Arc::new(Permits::new(1)))
            .map_err(anyhow::Error::msg)?;
    let engines = Arc::new(Engines {
        vad: Arc::new(SileroFactory::new(
            store.dir(settings.vad).join(vad_file),
            settings.end_of_turn,
        )),
        stt: HashMap::from([(locale, Arc::new(recognizer) as _)]),
        tts: HashMap::<Locale, Arc<dyn Synthesizer>>::new(),
        default_locale: locale,
        max_streams: 1,
    });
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
        "{seconds:.2} s of audio in {elapsed:.2} s, RTF {:.3} ({threads} threads, {}, VAD included)",
        elapsed / seconds.max(1e-6),
        spec.name
    );
    print_memory();
    Ok(())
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
