//! The environment a stdio server starts with.

use crate::domain::error::McpError;
use sintra_config::{McpServerConfig, SecretStore, expand};
use std::collections::BTreeMap;
use std::path::Path;

/// Variables passed through from Sintra's own environment. Everything else,
/// such as `SINTRA_GATEWAY_TOKEN` and provider keys, stays out of the child.
const PASS_THROUGH: &[&str] = &[
    "PATH",
    "HOME",
    "USER",
    "LOGNAME",
    "LANG",
    "LC_ALL",
    "LC_CTYPE",
    "TZ",
    "TMPDIR",
    "XDG_RUNTIME_DIR",
    "XDG_CACHE_HOME",
    "XDG_CONFIG_HOME",
    "XDG_DATA_HOME",
    "SSL_CERT_FILE",
    "SSL_CERT_DIR",
    "NODE_EXTRA_CA_CERTS",
    "HTTPS_PROXY",
    "HTTP_PROXY",
    "NO_PROXY",
    "https_proxy",
    "http_proxy",
    "no_proxy",
];

/// The child's whole environment: the pass-through variables, then
/// `env_file` (relative to `base_dir`), then `env` with `${NAME}` secrets
/// expanded. Later entries win.
pub fn child_environment(
    config: &McpServerConfig,
    base_dir: &Path,
    secrets: &SecretStore,
) -> Result<BTreeMap<String, String>, McpError> {
    let mut vars: BTreeMap<String, String> = PASS_THROUGH
        .iter()
        .filter_map(|name| Some((name.to_string(), std::env::var(name).ok()?)))
        .collect();
    if let Some(file) = &config.env_file {
        let path = base_dir.join(file);
        let entries = dotenvy::from_path_iter(&path)
            .map_err(|e| McpError::Config(format!("env_file {}: {e}", path.display())))?;
        for entry in entries {
            // The parser's message may quote the line, which can hold a key.
            let (key, value) = entry.map_err(|_| {
                McpError::Config(format!("env_file {} has an invalid line", path.display()))
            })?;
            vars.insert(key, value);
        }
    }
    for (key, value) in &config.env {
        let value = expand(value, |name| secrets.get(name)).map_err(McpError::Config)?;
        vars.insert(key.clone(), value);
    }
    Ok(vars)
}

#[cfg(test)]
mod tests {
    use super::child_environment;
    use sintra_config::{McpServerConfig, SecretStore};

    #[test]
    fn secrets_expand_and_the_gateway_token_stays_out() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("fs.env"), "FROM_FILE=1\n").unwrap();
        let secrets = SecretStore::load(&dir.path().join("s.toml")).unwrap();
        let name = sintra_config::SecretName::parse("MCP_TEST_ENV_TOKEN").unwrap();
        secrets.set(&name, "abc").unwrap();
        let config: McpServerConfig = toml::from_str(
            "name = \"fs\"\ncommand = \"x\"\nenv_file = \"fs.env\"\n\
             env = { TOKEN = \"t-${MCP_TEST_ENV_TOKEN}\" }\n",
        )
        .unwrap();
        let vars = child_environment(&config, dir.path(), &secrets).unwrap();
        assert_eq!(vars["TOKEN"], "t-abc");
        assert_eq!(vars["FROM_FILE"], "1");
        assert!(!vars.contains_key("SINTRA_GATEWAY_TOKEN"));
    }
}
