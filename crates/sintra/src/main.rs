//! The `sintra` binary: composition root and command-line interface.

mod cli;
mod extensions;
mod runtime;

use clap::Parser;
use tracing_subscriber::EnvFilter;

/// Environment variable with the log filter.
const LOG_ENV: &str = "SINTRA_LOG";

/// Targets kept at a level of their own unless `SINTRA_LOG` names them:
/// songbird's HLS reader warns hundreds of times a second ("Could not send
/// event: channel closed") whenever a SoundCloud track ends.
const QUIET: &[(&str, &str)] = &[("stream_lib", "stream_lib=error")];

/// `SINTRA_LOG` plus the [`QUIET`] targets it does not mention.
fn log_filter() -> EnvFilter {
    let spec = std::env::var(LOG_ENV).unwrap_or_default();
    QUIET
        .iter()
        .filter(|(target, _)| !spec.contains(target))
        .filter_map(|(_, directive)| directive.parse().ok())
        .fold(EnvFilter::from_env(LOG_ENV), EnvFilter::add_directive)
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(log_filter())
        .with_writer(std::io::stderr)
        .init();
    cli::Cli::parse().run()
}
