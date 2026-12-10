//! `sintra-speech`: local VAD, speech recognition and synthesis for Sintra,
//! served to the `sintra` core over a Unix socket (ADR 0003).

mod application;
mod cli;
mod domain;
mod infrastructure;

use clap::Parser;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_env("SINTRA_LOG"))
        .with_writer(std::io::stderr)
        .init();
    cli::Cli::parse().run()
}
