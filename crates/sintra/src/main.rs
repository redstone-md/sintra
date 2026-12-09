//! The `sintra` binary: composition root and command-line interface.

mod cli;
mod runtime;

use clap::Parser;

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_env("SINTRA_LOG"))
        .with_writer(std::io::stderr)
        .init();
    cli::Cli::parse().run()
}
