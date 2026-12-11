//! `sintra voice-test`: one voice turn without Discord. A WAV file goes
//! through the Discord audio path (48 kHz stereo, the speaker pipeline) to
//! the local `sintra-speech`; the transcript is routed like in a voice room
//! and the reply is synthesized locally.

use super::speech;
use anyhow::Context;
use sintra_config::Config;
use sintra_shared::Locale;
use sintra_voice::application::audio::{resample, to_stereo_i16};
use sintra_voice::{
    FastIntent, RecordAction, RecordingReport, SocketSpeech, VoiceChange, VoiceCommand,
    VoiceDecision, VoiceReport, VoiceTrial, VoiceWish, VolumeChange, clauses,
};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Discord's decoding rate.
const DISCORD_RATE: u32 = 48_000;
/// Longest wait for the engine to load its models and answer.
const STARTUP: Duration = Duration::from_secs(180);
/// Volume a dry run starts from, as a fresh voice room does.
const START_VOLUME: u8 = 50;

/// Options of `sintra voice-test`.
pub struct VoiceTestOptions {
    pub config: PathBuf,
    pub locale: Option<Locale>,
    pub reply_out: Option<PathBuf>,
    pub reply: Option<String>,
    pub speed: u32,
    pub wav: PathBuf,
}

pub fn run(options: VoiceTestOptions) -> anyhow::Result<()> {
    let config = Config::load(&options.config)?;
    let stereo = read_as_discord(&options.wav)?;
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(turn(options, config, stereo))
}

/// Starts the local engine and waits until it has loaded its models.
pub(super) async fn ready_engine(
    config: &Config,
    config_path: &Path,
) -> anyhow::Result<Arc<SocketSpeech>> {
    let engine = Arc::new(speech::engine(config, config_path));
    sintra_voice::SpeechPort::start(engine.as_ref());
    let started = Instant::now();
    while !engine.is_connected() {
        anyhow::ensure!(
            started.elapsed() < STARTUP,
            "sintra-speech did not answer in {} s; see its log above",
            STARTUP.as_secs()
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    println!(
        "engine ready after {:.1} s",
        started.elapsed().as_secs_f32()
    );
    Ok(engine)
}

async fn turn(options: VoiceTestOptions, config: Config, stereo: Vec<i16>) -> anyhow::Result<()> {
    let engine = ready_engine(&config, &options.config).await?;
    let pace = Duration::from_millis(20) / options.speed.max(1);
    let trial = VoiceTrial::new(engine, speech::router(&config)).with_pace(pace);
    let seconds = stereo.len() as f32 / (DISCORD_RATE * 2) as f32;
    println!(
        "audio: {seconds:.2} s, fed as 20 ms Discord packets at {}x",
        options.speed.max(1)
    );
    let Some(heard) = trial.listen(&stereo, options.locale).await? else {
        println!("heard: nothing (no speech detected)");
        return Ok(());
    };
    println!("transcript [{:?}]: {}", heard.locale, heard.text);
    println!(
        "timing: speech {}-{} ms, decode {} ms, {} partials, final {} ms after the last frame, confidence {:.2}",
        heard.info.start_ms,
        heard.info.end_ms,
        heard.info.decode_ms,
        heard.partials,
        heard.latency.as_millis(),
        heard.info.confidence
    );
    let reply = match &heard.decision {
        VoiceDecision::Ignore => {
            println!("decision: ignore (not addressed by name)");
            None
        }
        VoiceDecision::Listen => {
            println!("decision: listen (only the name; the next phrase counts as addressed)");
            None
        }
        VoiceDecision::Fast(intent) => {
            println!("decision: fast path {intent:?}");
            let report = rehearse(intent.clone(), config.voice.volume_ceiling);
            Some(report.text(heard.locale))
        }
        VoiceDecision::Agent { text, addressed } => {
            println!("decision: agent turn (addressed: {addressed}) with \"{text}\"");
            if let Some(reply) = options.reply.clone() {
                return streamed(&trial, &reply, heard.locale, options.reply_out.as_deref()).await;
            }
            println!("the LLM is not called here; the reply repeats the request");
            Some(match heard.locale {
                Locale::Ru => format!("Вы спросили: {text}"),
                Locale::En => format!("You asked: {text}"),
            })
        }
    };
    let Some(reply) = reply else {
        return Ok(());
    };
    let spoken = trial.speak(&reply, heard.locale).await?;
    let audio = spoken.duration().as_secs_f32();
    println!(
        "reply: \"{reply}\": {audio:.2} s at {} Hz, first audio after {} ms, done after {} ms (RTF {:.3})",
        spoken.sample_rate,
        spoken.first_audio.as_millis(),
        spoken.total.as_millis(),
        spoken.total.as_secs_f32() / audio.max(0.001)
    );
    if let Some(path) = options.reply_out {
        write_wav(&path, &spoken.pcm, spoken.sample_rate)?;
        println!("reply written to {}", path.display());
    }
    Ok(())
}

/// Speaks `reply` clause by clause, as a voice room speaks an agent reply
/// while the model writes it, and compares the wait for the first audio
/// with synthesizing the reply in one piece.
async fn streamed(
    trial: &VoiceTrial,
    reply: &str,
    locale: Locale,
    out: Option<&Path>,
) -> anyhow::Result<()> {
    let parts = clauses(reply);
    let started = Instant::now();
    let mut first_audio = None;
    let (mut pcm, mut rate) = (Vec::new(), 0);
    for part in &parts {
        let spoken = trial.speak(part, locale).await?;
        first_audio.get_or_insert(spoken.first_audio);
        pcm.extend(spoken.pcm);
        rate = spoken.sample_rate;
    }
    let all = started.elapsed();
    let whole = trial.speak(reply, locale).await?;
    println!(
        "reply streamed in {} clauses: first audio after {} ms, all synthesized after {} ms; in one piece first audio after {} ms",
        parts.len(),
        first_audio.unwrap_or_default().as_millis(),
        all.as_millis(),
        whole.first_audio.as_millis()
    );
    if let Some(path) = out {
        write_wav(path, &pcm, rate)?;
        println!("reply written to {}", path.display());
    }
    Ok(())
}

/// What the command would report in a voice room with nothing playing yet.
/// Nothing is played: music needs a voice channel to play into.
fn rehearse(intent: FastIntent, ceiling: u8) -> VoiceReport {
    match VoiceCommand::from(intent) {
        VoiceCommand::Play(query) => VoiceReport::Playing(query.text),
        VoiceCommand::Pause => VoiceReport::Paused,
        VoiceCommand::Resume => VoiceReport::Resumed,
        VoiceCommand::Stop => VoiceReport::Stopped,
        VoiceCommand::Skip => VoiceReport::Skipped(None),
        VoiceCommand::NowPlaying => VoiceReport::NowPlaying(None),
        VoiceCommand::Queue => VoiceReport::Queue {
            titles: Vec::new(),
            searching: Vec::new(),
        },
        VoiceCommand::Join => VoiceReport::Joined,
        VoiceCommand::Leave => VoiceReport::Left,
        VoiceCommand::Volume(VolumeChange::Mute) => VoiceReport::Muted,
        VoiceCommand::Volume(VolumeChange::Unmute) => VoiceReport::Unmuted(START_VOLUME),
        VoiceCommand::Volume(change) => VoiceReport::Volume(change.apply(START_VOLUME, ceiling)),
        VoiceCommand::Voice { change, .. } => match change {
            VoiceChange::Use(VoiceWish::Named(name)) => VoiceReport::Voice(name),
            VoiceChange::Use(wish) => VoiceReport::Voice(format!("{wish:?}").to_lowercase()),
            VoiceChange::Faster => VoiceReport::Speed(125),
            VoiceChange::Slower => VoiceReport::Speed(80),
            VoiceChange::NormalSpeed => VoiceReport::Speed(100),
            VoiceChange::Reset => VoiceReport::VoiceReset,
        },
        VoiceCommand::Voices => VoiceReport::Voices(Vec::new()),
        VoiceCommand::Sound { name, .. } => VoiceReport::SoundPlayed(name),
        VoiceCommand::Sounds => VoiceReport::Sounds(Vec::new()),
        VoiceCommand::Record(action) => VoiceReport::Recording(match action {
            RecordAction::Start => RecordingReport::Started,
            RecordAction::Stop => RecordingReport::Stopped {
                seconds: 0,
                layers: 0,
            },
            RecordAction::List => RecordingReport::List(Vec::new()),
            RecordAction::Play { .. } => RecordingReport::Playing(String::new()),
        }),
    }
}

/// Reads a WAV file of any rate and channel count as Discord would decode the
/// same speech: 48 kHz interleaved stereo.
fn read_as_discord(path: &Path) -> anyhow::Result<Vec<i16>> {
    let mut reader =
        hound::WavReader::open(path).with_context(|| format!("cannot read {}", path.display()))?;
    let spec = reader.spec();
    let interleaved: Vec<f32> = match spec.sample_format {
        hound::SampleFormat::Float => reader.samples::<f32>().collect::<Result<_, _>>()?,
        hound::SampleFormat::Int => {
            let scale = (1_i64 << (spec.bits_per_sample - 1)) as f32;
            reader
                .samples::<i32>()
                .map(|s| s.map(|v| v as f32 / scale))
                .collect::<Result<_, _>>()?
        }
    };
    let channels = usize::from(spec.channels.max(1));
    let mono: Vec<f32> = interleaved
        .chunks(channels)
        .map(|frame| frame.iter().sum::<f32>() / channels as f32)
        .collect();
    let at_48k = resample(&mono, spec.sample_rate, DISCORD_RATE)
        .map_err(|e| anyhow::anyhow!(e.message().to_owned()))?;
    Ok(to_stereo_i16(&at_48k))
}

pub(super) fn write_wav(path: &Path, pcm: &[i16], rate: u32) -> anyhow::Result<()> {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: rate,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut writer = hound::WavWriter::create(path, spec)
        .with_context(|| format!("cannot write {}", path.display()))?;
    for sample in pcm {
        writer.write_sample(*sample)?;
    }
    writer.finalize()?;
    Ok(())
}
