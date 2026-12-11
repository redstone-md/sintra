//! The `sintra` binary: composition root and command-line interface.

mod cli;
mod extensions;
mod legacy_owner;
mod lichess;
mod metrics;
mod model_limits;
mod recording;
mod runtime;
mod scheduler;
mod soundpad;
mod watch;

use clap::Parser;
use tracing_subscriber::EnvFilter;

/// Environment variable with the log filter.
const LOG_ENV: &str = "SINTRA_LOG";

/// Targets kept at a level of their own unless `SINTRA_LOG` names them:
/// songbird's HLS reader warns hundreds of times a second ("Could not send
/// event: channel closed") whenever a SoundCloud track ends.
/// songbird's receive task warns, with its whole state attached, for every
/// RTCP packet it cannot decrypt, which some Discord servers send all the
/// time without harm to audio.
/// chromiumoxide warns for every DevTools event newer than its protocol
/// types, which current Chrome sends many times a second; it skips them.
const QUIET: &[(&str, &str)] = &[
    ("stream_lib", "stream_lib=error"),
    ("udp_rx", "songbird::driver::tasks::udp_rx=error"),
    ("chromiumoxide", "chromiumoxide::handler=error"),
];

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
