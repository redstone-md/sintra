//! Opens an MCP session over stdio or streamable HTTP.

use crate::domain::error::McpError;
use crate::infrastructure::environment::child_environment;
use reqwest::header::{HeaderName, HeaderValue};
use rmcp::ServiceExt;
use rmcp::model::{ClientCapabilities, ClientConfig, Implementation};
use rmcp::service::{RoleClient, RunningService};
use rmcp::transport::streamable_http_client::StreamableHttpClientTransportConfig;
use rmcp::transport::{StreamableHttpClientTransport, TokioChildProcess};
use sintra_config::{McpServerConfig, SecretStore, expand};
use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, BufReader};

/// An open client session.
pub type Session = RunningService<RoleClient, ClientConfig>;

/// Longest stderr line of a child kept in the log.
const STDERR_LINE: usize = 300;

/// Starts the process or opens the HTTP session and runs the MCP handshake.
/// The caller bounds the time.
pub async fn connect(
    config: &McpServerConfig,
    base_dir: &Path,
    secrets: &SecretStore,
) -> Result<Session, McpError> {
    let client = ClientConfig::new(
        ClientCapabilities::default(),
        Implementation::new("sintra", env!("CARGO_PKG_VERSION")),
    );
    let started = match (&config.command, &config.url) {
        (Some(command), _) => {
            let process = spawn(config, command, base_dir, secrets)?;
            client.serve(process).await
        }
        (None, Some(url)) => client.serve(http(config, url, secrets)?).await,
        (None, None) => return Err(McpError::Config("set either command or url".into())),
    };
    started.map_err(|e| McpError::Connect(e.to_string()))
}

fn spawn(
    config: &McpServerConfig,
    command: &str,
    base_dir: &Path,
    secrets: &SecretStore,
) -> Result<TokioChildProcess, McpError> {
    let mut cmd = tokio::process::Command::new(command);
    cmd.args(&config.args)
        .env_clear()
        .envs(child_environment(config, base_dir, secrets)?)
        .current_dir(base_dir)
        .kill_on_drop(true);
    let (process, stderr) = TokioChildProcess::builder(cmd)
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| McpError::Connect(format!("cannot start {command}: {e}")))?;
    if let Some(stderr) = stderr {
        let server = config.name.clone();
        tokio::spawn(async move {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                let line: String = line.chars().take(STDERR_LINE).collect();
                tracing::debug!(%server, %line, "mcp server stderr");
            }
        });
    }
    Ok(process)
}

fn http(
    config: &McpServerConfig,
    url: &str,
    secrets: &SecretStore,
) -> Result<StreamableHttpClientTransport<reqwest::Client>, McpError> {
    let mut headers = HashMap::new();
    for (name, value) in &config.headers {
        let value = expand(value, |secret| secrets.get(secret)).map_err(McpError::Config)?;
        let name = HeaderName::from_bytes(name.as_bytes())
            .map_err(|_| McpError::Config(format!("invalid header name {name}")))?;
        let mut value = HeaderValue::from_str(&value)
            .map_err(|_| McpError::Config(format!("header {name} has an invalid value")))?;
        value.set_sensitive(true);
        headers.insert(name, value);
    }
    let client = reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .build()
        .map_err(|e| McpError::Connect(format!("cannot create the HTTP client: {e}")))?;
    let transport_config =
        StreamableHttpClientTransportConfig::with_uri(url).custom_headers(headers);
    Ok(StreamableHttpClientTransport::with_client(
        client,
        transport_config,
    ))
}
