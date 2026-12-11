//! `sintra-speech diagnose`: what each stage heard in a recording. Levels of
//! the input, the turns the VAD cut, the streaming model's text and the
//! second pass's text per turn, so a person can tell a bad microphone, a
//! cut phrase and a misheard word apart.

use super::bench::{local_engines, read_16k};
use crate::application::engines::Engines;
use crate::application::listener::Listener;
use crate::application::voice_bank::VoiceBank;
use crate::domain::levels::Levels;
use crate::domain::pcm::to_f32;
use crate::domain::settings::Settings;
use serde::Serialize;
use sintra_shared::Locale;
use sintra_speech_protocol::{FRAME_SAMPLES, SAMPLE_RATE, SpeechToCore};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

/// One turn as the VAD cut it and each recognizer heard it.
#[derive(Debug, Serialize)]
struct Turn {
    start_ms: u64,
    end_ms: u64,
    streaming: String,
    second_pass: Option<String>,
    confidence: f32,
    decode_ms: u32,
    name: bool,
}

/// The report for one file.
#[derive(Debug, Serialize)]
struct Report {
    file: PathBuf,
    seconds: f32,
    speech_db: f32,
    noise_db: f32,
    peak_db: f32,
    clipped: f32,
    problems: Vec<&'static str>,
    turns: Vec<Turn>,
}

/// Runs every file through the engine's VAD and recognizers and prints a
/// report per file, as text or as one JSON object per line.
pub fn run(
    settings: &Settings,
    locale: Locale,
    threads: Option<usize>,
    files: &[PathBuf],
    json: bool,
) -> anyhow::Result<()> {
    let threads = threads.unwrap_or(settings.stt_threads);
    let (full, models) = local_engines(settings, locale, threads, true)?;
    // The same loaded models without the second pass give the streaming text.
    let streaming = Arc::new(Engines {
        vad: full.vad.clone(),
        stt: full.stt.clone(),
        second_pass: HashMap::new(),
        tts: VoiceBank::none(locale),
        default_locale: locale,
        max_streams: 1,
    });
    let has_second_pass = !full.second_pass.is_empty();
    if !json {
        println!("models: {models}; names: {}\n", settings.names.join(", "));
    }
    for file in &expand(files)? {
        let pcm = read_16k(file)?;
        let levels = Levels::measure(&to_f32(&pcm), SAMPLE_RATE);
        let fast = finals(&streaming, locale, &pcm)?;
        let slow = if has_second_pass {
            finals(&full, locale, &pcm)?
        } else {
            Vec::new()
        };
        let turns = merge(fast, slow, has_second_pass, &settings.names);
        let report = Report {
            file: file.clone(),
            seconds: levels.seconds,
            speech_db: levels.speech_db,
            noise_db: levels.noise_db,
            peak_db: levels.peak_db,
            clipped: levels.clipped,
            problems: levels.problems(),
            turns,
        };
        if json {
            println!("{}", serde_json::to_string(&report)?);
        } else {
            print_report(&report);
        }
    }
    Ok(())
}

/// A final as the listener emitted it: start, end, text, confidence, decode.
type Final = (u64, u64, String, f32, u32);

fn finals(engines: &Arc<Engines>, locale: Locale, pcm: &[i16]) -> anyhow::Result<Vec<Final>> {
    let mut listener =
        Listener::new(0, engines.clone(), Some(locale), true).map_err(anyhow::Error::msg)?;
    let mut out = Vec::new();
    let mut collect = |event: SpeechToCore| {
        if let SpeechToCore::Final { text, info, .. } = event {
            out.push((
                info.start_ms,
                info.end_ms,
                text,
                info.confidence,
                info.decode_ms,
            ));
        }
    };
    // Trailing silence closes the last turn, as the core's silence tail does.
    let tail = std::iter::repeat_n(0, SAMPLE_RATE as usize * 2);
    let padded: Vec<i16> = pcm.iter().copied().chain(tail).collect();
    for frame in padded.chunks(FRAME_SAMPLES) {
        listener.push(frame, &mut collect);
    }
    listener.finish(&mut collect);
    Ok(out)
}

/// Pairs the two runs by turn start: the VAD is the same, so the turns are,
/// but either recognizer may have heard nothing in one of them.
fn merge(fast: Vec<Final>, slow: Vec<Final>, second: bool, names: &[String]) -> Vec<Turn> {
    let mut slow: HashMap<u64, Final> = slow.into_iter().map(|f| (f.0, f)).collect();
    let mut turns: Vec<Turn> = fast
        .into_iter()
        .map(|(start_ms, end_ms, text, confidence, decode_ms)| {
            let pass = slow.remove(&start_ms);
            Turn {
                start_ms,
                end_ms,
                streaming: text,
                confidence: pass.as_ref().map_or(confidence, |p| p.3),
                decode_ms: pass.as_ref().map_or(decode_ms, |p| p.4),
                second_pass: second.then(|| pass.map(|p| p.2).unwrap_or_default()),
                name: false,
            }
        })
        .collect();
    turns.extend(
        slow.into_values()
            .map(|(start_ms, end_ms, text, c, d)| Turn {
                start_ms,
                end_ms,
                streaming: String::new(),
                second_pass: Some(text),
                confidence: c,
                decode_ms: d,
                name: false,
            }),
    );
    turns.sort_by_key(|t| t.start_ms);
    for turn in &mut turns {
        let text = turn.second_pass.as_deref().unwrap_or(&turn.streaming);
        turn.name = names
            .iter()
            .any(|n| text.split_whitespace().any(|w| w == n.to_lowercase()));
    }
    turns
}

fn print_report(r: &Report) {
    println!(
        "{}: {:.1} s, speech {:.0} dBFS, background {:.0} dBFS, peak {:.0} dBFS, clipped {:.2}%",
        r.file.display(),
        r.seconds,
        r.speech_db,
        r.noise_db,
        r.peak_db,
        r.clipped * 100.0
    );
    for problem in &r.problems {
        println!("  ! {problem}");
    }
    if r.turns.is_empty() {
        println!("  no speech found: the VAD heard no turn");
    }
    for (i, t) in r.turns.iter().enumerate() {
        println!(
            "  turn {} at {:.2}-{:.2} s, confidence {:.2}, final decode {} ms{}",
            i + 1,
            t.start_ms as f32 / 1000.0,
            t.end_ms as f32 / 1000.0,
            t.confidence,
            t.decode_ms,
            if t.name { ", name heard" } else { "" }
        );
        println!("    streaming:   {}", t.streaming);
        if let Some(text) = &t.second_pass {
            println!("    second pass: {text}");
        }
    }
    println!();
}

/// The WAV files to read: each file as given, each directory's `.wav`
/// files (such as `speech.capture_dir`) in name order.
fn expand(paths: &[PathBuf]) -> anyhow::Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for path in paths {
        if !path.is_dir() {
            out.push(path.clone());
            continue;
        }
        let mut found: Vec<PathBuf> = std::fs::read_dir(path)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("wav")))
            .collect();
        found.sort();
        out.extend(found);
    }
    Ok(out)
}
