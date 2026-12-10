//! Checks of the `[mcp]` section.

use super::template::secret_refs;
use super::{McpConfig, McpServerConfig};

impl McpConfig {
    /// Checks the servers and the discovery limits.
    pub fn validate(&self) -> Result<(), String> {
        if !(1..=50).contains(&self.promote_turns) {
            return Err("mcp.promote_turns must be between 1 and 50".into());
        }
        if !(1..=20).contains(&self.search_results) {
            return Err("mcp.search_results must be between 1 and 20".into());
        }
        let mut names: Vec<&str> = Vec::new();
        for server in &self.servers {
            server.validate()?;
            if names.contains(&server.name.as_str()) {
                return Err(format!("mcp server {} is listed twice", server.name));
            }
            names.push(&server.name);
        }
        Ok(())
    }
}

impl McpServerConfig {
    /// Longest server name.
    pub const MAX_NAME: usize = 32;

    /// Checks one server.
    pub fn validate(&self) -> Result<(), String> {
        let name = &self.name;
        if !valid_name(name) {
            return Err(format!(
                "mcp server name {name:?} must be 1 to {} lowercase letters, digits \
                 and single hyphens, starting with a letter or digit",
                Self::MAX_NAME
            ));
        }
        let at = |what: &str| format!("mcp server {name}: {what}");
        match (&self.command, &self.url) {
            (Some(command), None) => {
                if command.trim().is_empty() {
                    return Err(at("command is empty"));
                }
                if !self.headers.is_empty() {
                    return Err(at("headers need a url server"));
                }
            }
            (None, Some(url)) => {
                if !(url.starts_with("https://") || url.starts_with("http://")) {
                    return Err(at("url must start with https:// or http://"));
                }
                if !self.args.is_empty() || !self.env.is_empty() || self.env_file.is_some() {
                    return Err(at("args, env and env_file need a command server"));
                }
            }
            _ => return Err(at("set either command or url")),
        }
        if !Self::TIMEOUT_SECS.contains(&self.timeout_secs) {
            return Err(at("timeout_secs must be between 1 and 600"));
        }
        if !Self::MAX_OUTPUT_CHARS.contains(&self.max_output_chars) {
            return Err(at("max_output_chars must be between 500 and 7500"));
        }
        for (key, value) in &self.env {
            if !env_name(key) {
                return Err(at(&format!("env name {key:?} is not a variable name")));
            }
            secret_refs(value).map_err(|e| at(&e))?;
        }
        for (key, value) in &self.headers {
            if !header_name(key) {
                return Err(at(&format!("header name {key:?} is not valid")));
            }
            secret_refs(value).map_err(|e| at(&e))?;
        }
        let capabilities = self
            .capability
            .iter()
            .chain(self.tools.values().filter_map(|t| t.capability.as_ref()));
        for capability in capabilities {
            if capability.trim().is_empty() || capability.contains(char::is_whitespace) {
                return Err(at("a capability is empty or has spaces"));
            }
        }
        if self.tools.keys().any(|tool| tool.trim().is_empty()) {
            return Err(at("a tool override has an empty name"));
        }
        Ok(())
    }

    /// Every secret the headers and environment reference.
    pub fn secret_names(&self) -> Vec<String> {
        let values = self.env.values().chain(self.headers.values());
        let mut names: Vec<String> = values
            .flat_map(|v| secret_refs(v).unwrap_or_default())
            .collect();
        names.sort();
        names.dedup();
        names
    }
}

fn valid_name(name: &str) -> bool {
    let bytes = name.as_bytes();
    !name.is_empty()
        && name.len() <= McpServerConfig::MAX_NAME
        && bytes
            .iter()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-')
        && bytes[0] != b'-'
        && bytes[bytes.len() - 1] != b'-'
        && !name.contains("--")
}

fn env_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
}

fn header_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "-_!#$%&'*+.^`|~".contains(c))
}

#[cfg(test)]
mod tests {
    use crate::domain::mcp::McpConfig;

    fn parse(text: &str) -> Result<McpConfig, String> {
        let config: McpConfig = toml::from_str(text).map_err(|e| e.to_string())?;
        config.validate().map(|()| config)
    }

    #[test]
    fn servers_are_checked() {
        let ok = parse(
            "[[servers]]\nname = \"fs\"\ncommand = \"npx\"\nargs = [\"-y\", \"pkg\"]\n\
             [[servers]]\nname = \"docs\"\nurl = \"https://x.example/mcp\"\n\
             headers = { Authorization = \"Bearer ${DOCS_TOKEN}\" }\n\
             [servers.tools.search]\nrisk = \"read\"\ncapability = \"mcp.docs.search\"\n",
        )
        .unwrap();
        let docs = ok.server("docs").unwrap();
        assert_eq!(docs.capability_of("search"), "mcp.docs.search");
        assert_eq!(docs.capability_of("fetch"), "mcp.docs");
        assert_eq!(docs.secret_names(), vec!["DOCS_TOKEN"]);
        for bad in [
            "[[servers]]\nname = \"Fs\"\ncommand = \"x\"\n",
            "[[servers]]\nname = \"a.b\"\ncommand = \"x\"\n",
            "[[servers]]\nname = \"fs\"\n",
            "[[servers]]\nname = \"fs\"\ncommand = \"x\"\nurl = \"https://a\"\n",
            "[[servers]]\nname = \"fs\"\nurl = \"ftp://a\"\n",
            "[[servers]]\nname = \"fs\"\ncommand = \"x\"\ntimeout_secs = 0\n",
            "[[servers]]\nname = \"fs\"\ncommand = \"x\"\nenv = { K = \"${SINTRA_GATEWAY_TOKEN}\" }\n",
            "[[servers]]\nname = \"fs\"\ncommand = \"x\"\n[[servers]]\nname = \"fs\"\ncommand = \"y\"\n",
        ] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
