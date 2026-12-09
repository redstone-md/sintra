//! Command-line interface.

mod check_config;
mod parse;

use clap::{Parser, Subcommand};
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
}

impl Cli {
    /// Runs the selected command.
    pub fn run(self) -> anyhow::Result<()> {
        match self.command {
            Command::CheckConfig { config } => check_config::run(&config),
            Command::Parse { phrase } => parse::run(&phrase),
        }
    }
}
