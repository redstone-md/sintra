//! `sintra sounds`: the soundpad from the command line: list it, search the
//! internet, fetch a sound and download the starter pack.

use crate::runtime::Runtime;
use clap::{Args, Subcommand};
use sintra_soundpad::{FetchRequest, STARTER, SoundFetcher, Target};
use std::path::PathBuf;
use std::time::Duration;

/// Configuration files the sound commands use.
#[derive(Debug, Args)]
pub struct SoundFiles {
    /// Path to sintra.toml; [voice] soundpad_dir is read from it.
    #[arg(long, short, env = "SINTRA_CONFIG", default_value = "sintra.toml")]
    config: PathBuf,
    /// Secrets file, for FREESOUND_API_KEY [default: sintra.secrets.toml next to the config].
    #[arg(long, env = "SINTRA_SECRETS")]
    secrets: Option<PathBuf>,
}

/// `sintra sounds` subcommands.
#[derive(Debug, Subcommand)]
pub enum SoundsCommand {
    /// List the soundpad.
    List(SoundFiles),
    /// Search MyInstants and, with FREESOUND_API_KEY, Freesound.
    Search {
        #[command(flatten)]
        files: SoundFiles,
        /// What the sound is, such as "sad trombone".
        query: String,
    },
    /// Download a sound into the soundpad: the best match of a query, or a
    /// sound page, audio file or video link.
    Fetch {
        #[command(flatten)]
        files: SoundFiles,
        /// Name to store it under [default: the source's title].
        #[arg(long)]
        name: Option<String>,
        /// Another name, such as the Russian one; repeat for more.
        #[arg(long = "alias")]
        aliases: Vec<String>,
        /// Where a clip of a video starts, in seconds.
        #[arg(long, default_value_t = 0)]
        start: u64,
        /// A query or a link.
        what: String,
    },
    /// Download the starter pack of meme sounds from MyInstants. The clips
    /// belong to their owners; nothing is downloaded unless you run this.
    Seed(SoundFiles),
}

impl SoundsCommand {
    /// Runs the subcommand.
    pub fn run(self) -> anyhow::Result<()> {
        let files = match &self {
            Self::List(files) | Self::Seed(files) => files,
            Self::Search { files, .. } | Self::Fetch { files, .. } => files,
        };
        let runtime = Runtime::load(&files.config, files.secrets.clone(), None)?;
        let fetcher = runtime.sounds.fetcher.clone();
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()?
            .block_on(self.execute(&fetcher))
    }

    async fn execute(self, fetcher: &SoundFetcher) -> anyhow::Result<()> {
        let pad = fetcher.soundpad();
        match self {
            Self::List(_) => {
                println!("{}", pad.dir().display());
                for sound in pad.list() {
                    let aliases = sound.aliases.join(", ");
                    println!("{}\t{}\t{}", sound.name, aliases, sound.source.as_str());
                }
            }
            Self::Search { query, .. } => {
                for found in fetcher.search(&query, 8).await {
                    println!(
                        "{}\t{}\t{}",
                        found.source.as_str(),
                        found.title,
                        found.audio_url
                    );
                }
            }
            Self::Fetch {
                name,
                aliases,
                start,
                what,
                ..
            } => {
                let target = if what.starts_with("http://") || what.starts_with("https://") {
                    Target::Url(what)
                } else {
                    Target::Query(what)
                };
                let request = FetchRequest {
                    name,
                    aliases,
                    start: Duration::from_secs(start),
                    ..FetchRequest::new(target)
                };
                let sound = fetcher
                    .fetch(request)
                    .await
                    .map_err(|e| anyhow::anyhow!(e.message().to_owned()))?;
                println!(
                    "added {} ({}, {} ms)",
                    sound.name, sound.file, sound.duration_ms
                );
            }
            Self::Seed(_) => {
                println!(
                    "downloading {} starter sounds from myinstants.com",
                    STARTER.len()
                );
                let report = fetcher.seed().await;
                if !report.added.is_empty() {
                    println!("added: {}", report.added.join(", "));
                }
                if !report.kept.is_empty() {
                    println!("already there: {}", report.kept.join(", "));
                }
                for (name, reason) in &report.failed {
                    println!("failed: {name}: {reason}");
                }
            }
        }
        Ok(())
    }
}
