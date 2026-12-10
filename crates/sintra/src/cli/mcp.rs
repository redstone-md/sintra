//! `sintra mcp`: add, list, show, test and remove MCP servers in `[mcp]`.

use crate::runtime::Runtime;
use anyhow::Context;
use clap::{Args, Subcommand};
use sintra_config::{McpServerConfig, ToolRisk};
use sintra_mcp::{ProbeReport, probe};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// Configuration files the MCP commands use.
#[derive(Debug, Args)]
pub struct McpFiles {
    /// Path to sintra.toml.
    #[arg(long, short, env = "SINTRA_CONFIG", default_value = "sintra.toml")]
    config: PathBuf,
    /// Secrets file [default: sintra.secrets.toml next to the config].
    #[arg(long, env = "SINTRA_SECRETS")]
    secrets: Option<PathBuf>,
}

/// `sintra mcp` subcommands. Edits rewrite sintra.toml without its comments;
/// a running `sintra serve` sees them after a restart.
#[derive(Debug, Subcommand)]
pub enum McpCommand {
    /// Add a server, or replace the one with the same name.
    Add(AddArgs),
    /// List the configured servers.
    List(McpFiles),
    /// Show a server's entry, its secrets and the tools it lists now.
    Show {
        #[command(flatten)]
        files: McpFiles,
        /// Server name.
        name: String,
    },
    /// Connect to a server once and list its tools.
    Test {
        #[command(flatten)]
        files: McpFiles,
        /// Server name.
        name: String,
    },
    /// Remove a server.
    Remove {
        #[command(flatten)]
        files: McpFiles,
        /// Server name.
        name: String,
    },
}

/// Options of `sintra mcp add`.
#[derive(Debug, Args)]
pub struct AddArgs {
    #[command(flatten)]
    files: McpFiles,
    /// Lowercase name, used in tool names as mcp.<name>.<tool>.
    name: String,
    /// Streamable HTTP endpoint instead of a command.
    #[arg(long, conflicts_with = "command")]
    url: Option<String>,
    /// HTTP header as NAME=VALUE; reference secrets as ${SECRET_NAME}.
    #[arg(long = "header", value_parser = pair)]
    headers: Vec<(String, String)>,
    /// Environment variable as NAME=VALUE; reference secrets as ${SECRET_NAME}.
    #[arg(long = "env", value_parser = pair)]
    env: Vec<(String, String)>,
    /// File of NAME=value lines for the child, relative to sintra.toml.
    #[arg(long)]
    env_file: Option<PathBuf>,
    /// Keep the tools out of the prompt until tools.search finds them.
    #[arg(long)]
    hidden: bool,
    /// Connect on first use instead of at start (implies --hidden).
    #[arg(long)]
    deferred: bool,
    /// Seconds for connecting and for each call.
    #[arg(long, default_value_t = 30)]
    timeout: u16,
    /// ACL capability of the tools [default: mcp.<name>].
    #[arg(long)]
    capability: Option<String>,
    /// Risk of the tools: read, act, sensitive or exfil.
    #[arg(long, default_value = "act", value_parser = risk)]
    risk: ToolRisk,
    /// Add the entry switched off.
    #[arg(long)]
    disabled: bool,
    /// The command and its arguments, after `--`.
    #[arg(last = true)]
    command: Vec<String>,
}

fn pair(text: &str) -> Result<(String, String), String> {
    text.split_once('=')
        .map(|(k, v)| (k.trim().to_owned(), v.to_owned()))
        .ok_or_else(|| "expected NAME=VALUE".into())
}

fn risk(text: &str) -> Result<ToolRisk, String> {
    toml::Value::String(text.to_owned())
        .try_into()
        .map_err(|_| "expected read, act, sensitive or exfil".into())
}

impl McpCommand {
    /// Runs the subcommand.
    pub fn run(self) -> anyhow::Result<()> {
        match self {
            Self::Add(args) => add(args),
            Self::List(files) => list(&files),
            Self::Show { files, name } => show(&files, &name),
            Self::Test { files, name } => {
                let report = test(&files, &name)?;
                print_report(&report);
                anyhow::ensure!(report.ok, "the server did not answer");
                Ok(())
            }
            Self::Remove { files, name } => remove(&files, &name),
        }
    }
}

fn runtime(files: &McpFiles) -> anyhow::Result<Runtime> {
    Runtime::load(&files.config, files.secrets.clone(), None)
}

fn add(args: AddArgs) -> anyhow::Result<()> {
    let runtime = runtime(&args.files)?;
    let mut command = args.command.into_iter();
    let entry = McpServerConfig {
        name: args.name,
        enabled: !args.disabled,
        command: command.next(),
        args: command.collect(),
        env: args.env.into_iter().collect::<BTreeMap<_, _>>(),
        env_file: args.env_file,
        url: args.url,
        headers: args.headers.into_iter().collect(),
        hidden: args.hidden,
        deferred: args.deferred,
        timeout_secs: args.timeout,
        max_output_chars: 6_000,
        capability: args.capability,
        risk: args.risk,
        tools: BTreeMap::new(),
    };
    let name = entry.name.clone();
    let mut config = (*runtime.store.get()).clone();
    config.mcp.upsert(entry);
    runtime.store.replace(config)?;
    println!("saved mcp server {name}; check it with `sintra mcp test {name}`");
    Ok(())
}

fn list(files: &McpFiles) -> anyhow::Result<()> {
    let runtime = runtime(files)?;
    let servers = runtime.store.get().mcp.servers.clone();
    if servers.is_empty() {
        println!("no mcp servers; add one with `sintra mcp add`");
    }
    for server in servers {
        let target = server
            .url
            .clone()
            .or(server.command.clone())
            .unwrap_or_default();
        let mut flags = Vec::new();
        for (on, flag) in [
            (!server.enabled, "disabled"),
            (server.hidden, "hidden"),
            (server.deferred, "deferred"),
        ] {
            if on {
                flags.push(flag);
            }
        }
        println!("{:<20} {target} {}", server.name, flags.join(" "));
    }
    Ok(())
}

fn show(files: &McpFiles, name: &str) -> anyhow::Result<()> {
    let runtime = runtime(files)?;
    let entry = entry(&runtime, name)?;
    print!("{}", toml::to_string_pretty(&entry)?);
    for secret in entry.secret_names() {
        let state = match runtime.secrets.source(&secret) {
            Some(source) => format!("set ({source:?})").to_lowercase(),
            None => "missing".to_owned(),
        };
        println!("secret {secret}: {state}");
    }
    print_report(&test(files, name)?);
    Ok(())
}

fn test(files: &McpFiles, name: &str) -> anyhow::Result<ProbeReport> {
    let runtime = runtime(files)?;
    let entry = entry(&runtime, name)?;
    let base = runtime.extensions.mcp.base_dir().to_path_buf();
    let secrets = runtime.secrets.clone();
    let report = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(probe(entry, &base, secrets));
    Ok(report)
}

fn remove(files: &McpFiles, name: &str) -> anyhow::Result<()> {
    let runtime = runtime(files)?;
    let mut config = (*runtime.store.get()).clone();
    anyhow::ensure!(config.mcp.remove(name), "no mcp server named {name}");
    runtime.store.replace(config)?;
    println!("removed mcp server {name}");
    Ok(())
}

fn entry(runtime: &Runtime, name: &str) -> anyhow::Result<McpServerConfig> {
    runtime
        .store
        .get()
        .mcp
        .server(name)
        .cloned()
        .with_context(|| format!("no mcp server named {name}"))
}

fn print_report(report: &ProbeReport) {
    match &report.error {
        None => println!(
            "connected in {} ms, {} tools:",
            report.elapsed_ms,
            report.tools.len()
        ),
        Some(error) => println!("failed after {} ms: {error}", report.elapsed_ms),
    }
    for tool in &report.tools {
        let off = if tool.enabled { "" } else { " (off)" };
        println!(
            "  {}{off} [{}] {}",
            tool.name, tool.capability, tool.description
        );
    }
}
