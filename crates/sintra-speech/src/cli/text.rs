//! `sintra-speech text`: the text front-end on its own, for checking how a
//! reply will be read and measuring its cost.

use crate::domain::settings::Settings;
use crate::domain::text::StressMarks;
use crate::infrastructure::models::store::ModelStore;
use crate::infrastructure::sherpa::voice_bank;
use sintra_shared::Locale;
use std::io::BufRead;
use std::time::Instant;

/// Prints every line of standard input as prepared for a voice, then the
/// mean time per line on standard error.
pub fn run(settings: &Settings, locale: Locale, stress: bool) -> anyhow::Result<()> {
    let store = ModelStore::new(settings.models_dir.clone());
    let frontend = voice_bank(settings, &store, 1).frontend().clone();
    let marks = if stress {
        StressMarks::Plus
    } else {
        StressMarks::None
    };
    let (mut lines, started) = (0u32, Instant::now());
    for line in std::io::stdin().lock().lines() {
        println!("{}", frontend.prepare(&line?, Some(locale), marks));
        lines += 1;
    }
    let ms = started.elapsed().as_secs_f64() * 1000.0 / f64::from(lines.max(1));
    eprintln!("{lines} lines, {ms:.1} ms per line");
    Ok(())
}
