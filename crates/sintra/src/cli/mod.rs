//! Command-line interface.

mod audition;
mod auth;
mod channels;
mod chat;
mod check_config;
mod mcp;
mod parse;
mod serve;
mod skills;
mod sounds;
mod speech;
#[cfg(feature = "discord")]
mod voice;
mod voice_test;

use clap::{Args, Parser, Subcommand};
use sintra_shared::Locale;
use std::net::SocketAddr;
use std::path::PathBuf;

/// Self-hosted voice and chat assistant.
#[derive(Debug, Parser)]
#[command(name = "sintra", version, about)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

/// Files `serve` and `chat` share.
#[derive(Debug, Args)]
struct Files {
    /// Path to sintra.toml.
    #[arg(long, short, env = "SINTRA_CONFIG", default_value = "sintra.toml")]
    config: PathBuf,
    /// Secrets file for keys and bot tokens [default: sintra.secrets.toml next to the config].
    #[arg(long, env = "SINTRA_SECRETS")]
    secrets: Option<PathBuf>,
    /// Access policy and people [default: acl.toml next to the config].
    #[arg(long, env = "SINTRA_ACL")]
    acl: Option<PathBuf>,
    /// Chat history database [default: sintra.db next to the config].
    #[arg(long, env = "SINTRA_DB")]
    db: Option<PathBuf>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Validate a configuration file and print a summary.
    CheckConfig {
        /// Path to sintra.toml.
        #[arg(long, short, env = "SINTRA_CONFIG", default_value = "sintra.toml")]
        config: PathBuf,
    },
    /// Send one message to the agent and print the reply.
    Chat {
        #[command(flatten)]
        files: Files,
        /// Keep the conversation under this name in the database, so the next
        /// `sintra chat --session <name>` continues it.
        #[arg(long)]
        session: Option<String>,
        /// The message, for example "Который час?".
        message: String,
    },
    /// Sign in to accounts used as LLM providers, such as ChatGPT.
    Auth {
        #[command(subcommand)]
        command: auth::AuthCommand,
    },
    /// Manage MCP servers in [mcp].
    Mcp {
        #[command(subcommand)]
        command: mcp::McpCommand,
    },
    /// Manage skills: SKILL.md files the assistant can follow.
    Skills {
        #[command(subcommand)]
        command: skills::SkillsCommand,
    },
    /// Manage the soundpad: list, search the internet, fetch and seed.
    Sounds {
        #[command(subcommand)]
        command: sounds::SoundsCommand,
    },
    /// Show how Sintra understands a phrase: addressing and fast command.
    Parse {
        /// The phrase, for example "Синтра, включи джаз".
        phrase: String,
    },
    /// Serve the HTTP API, the chat channels and, optionally, the web dashboard.
    ///
    /// The API token is read from SINTRA_GATEWAY_TOKEN (at least 32 characters).
    Serve {
        #[command(flatten)]
        files: Files,
        /// Address and port to listen on.
        #[arg(long, default_value = "127.0.0.1:7400")]
        listen: SocketAddr,
        /// Directory with the built dashboard; without it only the API is served.
        #[arg(long)]
        web_dir: Option<PathBuf>,
    },
    /// Run one voice turn from a WAV file through the local sintra-speech,
    /// without Discord: transcript, addressing, fast command and a spoken
    /// reply. With --say, render a reply with expressive tags instead.
    VoiceTest {
        /// Path to sintra.toml; its [speech] and [voice] sections are used.
        #[arg(long, short, env = "SINTRA_CONFIG", default_value = "sintra.toml")]
        config: PathBuf,
        /// Recognizer language [default: speech.default_locale].
        #[arg(long, value_parser = parse_locale)]
        locale: Option<Locale>,
        /// Write the spoken reply to this WAV file.
        #[arg(long, alias = "out")]
        reply_out: Option<PathBuf>,
        /// Speak this text with expressive tags, such as
        /// "[радостно] Готово! [звук:фанфары]", as a voice room would.
        #[arg(long, conflicts_with_all = ["reply", "wav"])]
        say: Option<String>,
        /// Answer an agent turn with this text, spoken sentence by sentence
        /// as a voice room speaks a streamed reply.
        #[arg(long)]
        reply: Option<String>,
        /// Feed the audio this many times faster than real time.
        #[arg(long, default_value_t = 1)]
        speed: u32,
        /// The utterance: a WAV file of any rate, for example from
        /// `sintra-speech say`.
        #[arg(required_unless_present = "say")]
        wav: Option<PathBuf>,
    },
}

fn parse_locale(text: &str) -> Result<Locale, String> {
    match text {
        "ru" => Ok(Locale::Ru),
        "en" => Ok(Locale::En),
        _ => Err("expected ru or en".into()),
    }
}

impl Cli {
    /// Runs the selected command.
    pub fn run(self) -> anyhow::Result<()> {
        match self.command {
            Command::CheckConfig { config } => check_config::run(&config),
            Command::Chat {
                files,
                session,
                message,
            } => chat::run(chat::ChatOptions {
                config: files.config,
                secrets: files.secrets,
                acl: files.acl,
                db: files.db,
                session,
                message,
            }),
            Command::Auth { command } => command.run(),
            Command::Mcp { command } => command.run(),
            Command::Skills { command } => command.run(),
            Command::Sounds { command } => command.run(),
            Command::Parse { phrase } => parse::run(&phrase),
            Command::VoiceTest {
                config,
                locale,
                reply_out,
                reply,
                say,
                speed,
                wav,
            } => match (say, wav) {
                (Some(text), _) => audition::run(&config, &text, locale, reply_out),
                (None, Some(wav)) => voice_test::run(voice_test::VoiceTestOptions {
                    config,
                    locale,
                    reply_out,
                    reply,
                    speed,
                    wav,
                }),
                (None, None) => unreachable!("clap requires a WAV file without --say"),
            },
            Command::Serve {
                files,
                listen,
                web_dir,
            } => serve::run(serve::ServeOptions {
                config: files.config,
                listen,
                web_dir,
                secrets: files.secrets,
                acl: files.acl,
                db: files.db,
            }),
        }
    }
}
