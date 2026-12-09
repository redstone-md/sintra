//! Command-line interface.

mod check_config;
mod parse;
mod serve;

use clap::{Parser, Subcommand};
use std::net::SocketAddr;
use std::path::PathBuf;

/// Self-hosted voice and chat assistant.
#[derive(Debug, Parser)]
#[command(name = "sintra", version, about)]
pub struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Validate a configuration file and print a summary.
    CheckConfig {
        /// Path to sintra.toml.
        #[arg(long, short, env = "SINTRA_CONFIG", default_value = "sintra.toml")]
        config: PathBuf,
    },
    /// Show how Sintra understands a phrase: addressing and fast command.
    Parse {
        /// The phrase, for example "Синтра, включи джаз".
        phrase: String,
    },
    /// Serve the HTTP API and, optionally, the web dashboard.
    ///
    /// The API token is read from SINTRA_GATEWAY_TOKEN (at least 32 characters).
    Serve {
        /// Path to sintra.toml.
        #[arg(long, short, env = "SINTRA_CONFIG", default_value = "sintra.toml")]
        config: PathBuf,
        /// Address and port to listen on.
        #[arg(long, default_value = "127.0.0.1:7400")]
        listen: SocketAddr,
        /// Directory with the built dashboard; without it only the API is served.
        #[arg(long)]
        web_dir: Option<PathBuf>,
        /// Secrets file for keys entered in the dashboard [default: sintra.secrets.toml
        /// next to the config].
        #[arg(long, env = "SINTRA_SECRETS")]
        secrets: Option<PathBuf>,
    },
}

impl Cli {
    /// Runs the selected command.
    pub fn run(self) -> anyhow::Result<()> {
        match self.command {
            Command::CheckConfig { config } => check_config::run(&config),
            Command::Parse { phrase } => parse::run(&phrase),
            Command::Serve {
                config,
                listen,
                web_dir,
                secrets,
            } => serve::run(serve::ServeOptions {
                config,
                listen,
                web_dir,
                secrets,
            }),
        }
    }
}
