//! Command-line interface.

mod bench;
mod cloud;
mod diagnose;
mod models;
mod probe;
mod serve;
mod text;
mod voices;

use crate::domain::settings::Settings;
use clap::{Parser, Subcommand};
use sintra_config::{Config, Profile, SpeechConfig};
use sintra_shared::Locale;
use sintra_speech_protocol::Endpoint;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};

/// Local speech for Sintra: VAD, recognition and synthesis on this machine.
#[derive(Debug, Parser)]
#[command(name = "sintra-speech", version, about)]
pub struct Cli {
    /// Path to sintra.toml; its [speech] section and profile are used. Without
    /// the file the defaults apply, with the profile detected (`auto`).
    #[arg(
        long,
        short,
        global = true,
        env = "SINTRA_CONFIG",
        default_value = "sintra.toml"
    )]
    config: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Load the models and serve the speech protocol.
    Serve {
        /// Unix socket path [default: speech.socket].
        #[arg(long)]
        socket: Option<PathBuf>,
        /// Also listen on TCP, for a core on another machine [default: speech.tcp].
        #[arg(long)]
        tcp: Option<SocketAddr>,
    },
    /// List, download or verify models.
    Models {
        #[command(subcommand)]
        command: ModelsCommand,
    },
    /// List the voices: installed, configured and their licences.
    Voices {
        #[command(subcommand)]
        command: VoicesCommand,
    },
    /// Synthesize text to a WAV file with the configured or a named voice.
    Say {
        /// Voice language; ignored when --voice names a voice.
        #[arg(long, value_parser = parse_locale, default_value = "ru")]
        locale: Locale,
        /// Catalog name of the voice, such as piper-ru-irina.
        #[arg(long)]
        voice: Option<String>,
        /// Speaking rate as a factor of normal, 0.5-2.0.
        #[arg(long)]
        speed: Option<f32>,
        /// Output WAV file.
        #[arg(long, short)]
        output: PathBuf,
        /// ONNX threads [default: from the profile].
        #[arg(long)]
        threads: Option<usize>,
        /// The text.
        text: String,
    },
    /// Print each line of standard input as a voice would be given it.
    Text {
        /// Language of the text.
        #[arg(long, value_parser = parse_locale, default_value = "ru")]
        locale: Locale,
        /// Add `+` stress marks, as Vosk voices get them.
        #[arg(long)]
        stress: bool,
    },
    /// Run a WAV file through VAD and recognition and report the real-time factor.
    Transcribe {
        /// Recognizer language.
        #[arg(long, value_parser = parse_locale, default_value = "ru")]
        locale: Locale,
        /// ONNX threads [default: from the profile].
        #[arg(long)]
        threads: Option<usize>,
        /// Input WAV file, mono; resampled to 16 kHz if needed.
        wav: PathBuf,
    },
    /// Show what each stage heard in recordings: input levels, the turns the
    /// VAD cut, the streaming and the second-pass text of each turn.
    Diagnose {
        /// Recognizer language.
        #[arg(long, value_parser = parse_locale, default_value = "ru")]
        locale: Locale,
        /// ONNX threads [default: from the profile].
        #[arg(long)]
        threads: Option<usize>,
        /// One JSON object per file instead of text.
        #[arg(long)]
        json: bool,
        /// WAV files, mono, any rate; directories add their WAV files
        /// (such as speech.capture_dir).
        #[arg(required = true)]
        files: Vec<PathBuf>,
    },
    /// Send a WAV file to the [speech.nvidia] endpoint (the audio leaves the
    /// machine) and print the text and the round trip of each call.
    Cloud {
        /// Language sent unless speech.nvidia.language is multi.
        #[arg(long, value_parser = parse_locale, default_value = "ru")]
        locale: Locale,
        /// Calls to make, to see the round trip once the connection is warm.
        #[arg(long, default_value_t = 3)]
        repeat: u32,
        /// Input WAV file, mono; resampled to 16 kHz if needed.
        wav: PathBuf,
    },
    /// Connect to a running server, stream a WAV file and print the events.
    Probe {
        /// Language to open the stream with.
        #[arg(long, value_parser = parse_locale)]
        locale: Option<Locale>,
        /// Also ask the server to speak this text and report the audio received.
        #[arg(long)]
        say: Option<String>,
        /// Catalog name of the voice for --say.
        #[arg(long)]
        voice: Option<String>,
        /// Unix socket path [default: speech.socket].
        #[arg(long)]
        socket: Option<PathBuf>,
        /// Connect over TCP instead of the Unix socket.
        #[arg(long)]
        tcp: Option<SocketAddr>,
        /// Input WAV file, mono; resampled to 16 kHz if needed.
        wav: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
enum VoicesCommand {
    /// Show every voice with its language, gender, size and install state.
    List,
}

#[derive(Debug, Subcommand)]
enum ModelsCommand {
    /// Show the catalog and what is installed.
    List,
    /// Download models; without names, every model the configuration uses.
    Download {
        /// Catalog names.
        names: Vec<String>,
    },
    /// Re-hash installed models; without names, every model the configuration uses.
    Verify {
        /// Catalog names.
        names: Vec<String>,
    },
}

impl Cli {
    /// Runs the selected command.
    pub fn run(self) -> anyhow::Result<()> {
        let settings = load_settings(&self.config)?;
        match self.command {
            Command::Serve { socket, tcp } => serve::run(settings, &self.config, socket, tcp),
            Command::Models { command } => match command {
                ModelsCommand::List => models::list(&settings),
                ModelsCommand::Download { names } => models::download(&settings, &names),
                ModelsCommand::Verify { names } => models::verify(&settings, &names),
            },
            Command::Voices {
                command: VoicesCommand::List,
            } => voices::list(&settings),
            Command::Say {
                locale,
                voice,
                speed,
                output,
                threads,
                text,
            } => {
                let options = bench::SayOptions {
                    locale,
                    voice,
                    speed,
                    threads,
                };
                bench::say(&settings, options, &text, &output)
            }
            Command::Text { locale, stress } => text::run(&settings, locale, stress),
            Command::Transcribe {
                locale,
                threads,
                wav,
            } => bench::transcribe(&settings, locale, threads, &wav),
            Command::Diagnose {
                locale,
                threads,
                json,
                files,
            } => diagnose::run(&settings, locale, threads, &files, json),
            Command::Cloud {
                locale,
                repeat,
                wav,
            } => cloud::run(&self.config, locale, repeat, &wav),
            Command::Probe {
                locale,
                say,
                voice,
                socket,
                tcp,
                wav,
            } => {
                let endpoint = match (tcp, socket) {
                    (Some(addr), _) => Endpoint::Tcp(addr),
                    (None, socket) => Endpoint::Unix(socket.unwrap_or(settings.socket)),
                };
                probe::run(endpoint, locale, say.map(|text| (text, voice)), &wav)
            }
        }
    }
}

/// Reads the `[speech]` section, or the defaults when the file does not exist.
fn load_settings(path: &Path) -> anyhow::Result<Settings> {
    let (speech, profile, names) = if path.exists() {
        let config = Config::load(path)?;
        (config.speech, config.profile, config.voice.names)
    } else {
        tracing::info!("{} not found; using the defaults", path.display());
        (SpeechConfig::default(), Profile::Auto, Vec::new())
    };
    Ok(Settings::resolve(&speech, profile, path)
        .map_err(anyhow::Error::msg)?
        .with_names(&names))
}

fn parse_locale(text: &str) -> Result<Locale, String> {
    match text {
        "ru" => Ok(Locale::Ru),
        "en" => Ok(Locale::En),
        _ => Err("expected ru or en".into()),
    }
}

/// A single-threaded Tokio runtime: the heavy work runs on blocking threads.
fn runtime() -> anyhow::Result<tokio::runtime::Runtime> {
    Ok(tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?)
}
