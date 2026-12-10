//! `sintra voice-test --say`: renders a reply with expressive tags through
//! the local `sintra-speech` as a voice room would play it, so tags and
//! sound effects can be heard without Discord.

use super::speech;
use super::voice_test::{ready_engine, write_wav};
use sintra_config::Config;
use sintra_shared::Locale;
use sintra_voice::{Audition, Cue, VoiceTrial};
use std::path::{Path, PathBuf};

/// Renders `text`, prints each cue with its length and peak, and writes
/// the result to `out` when given.
pub fn run(
    config_path: &Path,
    text: &str,
    locale: Option<Locale>,
    out: Option<PathBuf>,
) -> anyhow::Result<()> {
    let config = Config::load(config_path)?;
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(render(config_path, config, text, locale, out))
}

async fn render(
    config_path: &Path,
    config: Config,
    text: &str,
    locale: Option<Locale>,
    out: Option<PathBuf>,
) -> anyhow::Result<()> {
    let engine = ready_engine(&config, config_path).await?;
    let trial = VoiceTrial::new(engine, speech::router(&config));
    let sounds = speech::sounds(&config, config_path);
    let audition = Audition::new(&trial, &sounds, config.speech.tts_speed());
    let rendered = audition
        .render(text, locale)
        .await
        .map_err(|e| anyhow::anyhow!(e.message().to_owned()))?;
    for step in &rendered.steps {
        let what = match &step.cue {
            Cue::Say { text, prosody } => format!(
                "say \"{text}\" (gain {:+.1} dB, speed x{:.2}, pitch {:+.1} st{})",
                prosody.gain_db,
                prosody.speed,
                prosody.pitch,
                if prosody.whisper { ", whisper" } else { "" }
            ),
            Cue::Sound(sound) => format!("sound {}", sound.key()),
            Cue::Pause(_) => "pause".to_owned(),
        };
        println!(
            "{what}: {:.2} s, peak {:.1} dBFS",
            step.length.as_secs_f32(),
            dbfs(step.peak)
        );
    }
    let clip = &rendered.clip;
    println!(
        "total {:.2} s at {} Hz, peak {:.1} dBFS",
        clip.duration().as_secs_f32(),
        clip.rate,
        dbfs(clip.peak())
    );
    if let Some(path) = out {
        write_wav(&path, &clip.pcm, clip.rate)?;
        println!("written to {}", path.display());
    }
    Ok(())
}

fn dbfs(level: f32) -> f32 {
    20.0 * level.max(1e-6).log10()
}
