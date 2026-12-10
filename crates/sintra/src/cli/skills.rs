//! `sintra skills`: list, install from GitHub and remove skills.

use crate::runtime::Runtime;
use clap::{Args, Subcommand};
use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

/// Configuration files the skill commands use.
#[derive(Debug, Args)]
pub struct SkillFiles {
    /// Path to sintra.toml; workspace skills live in skills/ beside it.
    #[arg(long, short, env = "SINTRA_CONFIG", default_value = "sintra.toml")]
    config: PathBuf,
    /// Secrets file, for GITHUB_TOKEN [default: sintra.secrets.toml next to the config].
    #[arg(long, env = "SINTRA_SECRETS")]
    secrets: Option<PathBuf>,
}

/// `sintra skills` subcommands.
#[derive(Debug, Subcommand)]
pub enum SkillsCommand {
    /// List the skills from the workspace, the data directory and the builtins.
    List(SkillFiles),
    /// Install a skill from GitHub: owner/repo/path[@ref] or a tree or blob URL.
    Install {
        #[command(flatten)]
        files: SkillFiles,
        /// Install without asking; for scripts.
        #[arg(long)]
        yes: bool,
        /// Where the skill is.
        source: String,
    },
    /// Remove an installed skill.
    Remove {
        #[command(flatten)]
        files: SkillFiles,
        /// Skill name.
        name: String,
    },
}

impl SkillsCommand {
    /// Runs the subcommand.
    pub fn run(self) -> anyhow::Result<()> {
        match self {
            Self::List(files) => list(&files),
            Self::Install { files, yes, source } => install(&files, &source, yes),
            Self::Remove { files, name } => {
                runtime(&files)?.extensions.installer()?.remove(&name)?;
                println!("removed skill {name}");
                Ok(())
            }
        }
    }
}

fn runtime(files: &SkillFiles) -> anyhow::Result<Runtime> {
    Runtime::load(&files.config, files.secrets.clone(), None)
}

fn list(files: &SkillFiles) -> anyhow::Result<()> {
    let runtime = runtime(files)?;
    let installer = runtime.extensions.installer()?;
    for skill in runtime.extensions.skills.list() {
        let lock = format!("{:?}", installer.lock_state(&skill.name)).to_lowercase();
        println!(
            "{:<24} {:<9} {:<10} {}",
            skill.name,
            format!("{:?}", skill.tier).to_lowercase(),
            lock,
            skill.description
        );
    }
    Ok(())
}

fn install(files: &SkillFiles, source: &str, yes: bool) -> anyhow::Result<()> {
    let runtime = runtime(files)?;
    let installer = runtime.extensions.installer()?;
    let tokio = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let (preview, skill_files) = tokio.block_on(installer.preview(source))?;
    println!("skill:       {}", preview.name);
    println!("description: {}", preview.description);
    println!("source:      {}", preview.source);
    println!("files:       {} ({} bytes)", preview.files, preview.bytes);
    println!("sha256:      {}", preview.sha256);
    if preview.replaces {
        println!("replaces the installed skill {}", preview.name);
    }
    if !yes && !confirm()? {
        anyhow::bail!("not installed");
    }
    // The files the owner just saw, not a second download.
    let installed = installer.install_files(&preview.source, &skill_files, true)?;
    println!(
        "installed {}; it is offered from the next turn",
        installed.name
    );
    Ok(())
}

/// Asks on the terminal; without one, `--yes` is required.
fn confirm() -> anyhow::Result<bool> {
    anyhow::ensure!(
        std::io::stdin().is_terminal(),
        "skills run with the assistant's tools: review the preview and pass --yes to install"
    );
    print!("Install this skill? [y/N] ");
    std::io::stdout().flush()?;
    let mut answer = String::new();
    std::io::stdin().lock().read_line(&mut answer)?;
    Ok(matches!(answer.trim(), "y" | "Y" | "yes"))
}
