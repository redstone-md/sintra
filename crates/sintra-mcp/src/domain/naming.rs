//! Tool names: `mcp.<server>.<tool>`, safe for every LLM API.

use sha2::{Digest, Sha256};

/// Longest name on the wire, where `.` travels as `__` (OpenAI's limit).
const MAX_WIRE_LEN: usize = 64;

/// The registry name of `tool` on `server`. The server name is already
/// validated; the tool's own name is reduced to `[A-Za-z0-9_-]` without
/// double underscores, because the LLM layer sends `.` as `__`. Names that
/// would pass 64 characters on the wire are shortened and end in a hash of
/// the original, so they stay unique and stable.
pub fn tool_name(server: &str, tool: &str) -> String {
    let mut clean = String::with_capacity(tool.len());
    for c in tool.chars() {
        let c = if c.is_ascii_alphanumeric() || c == '-' {
            c
        } else {
            '_'
        };
        if !(c == '_' && clean.ends_with('_')) {
            clean.push(c);
        }
    }
    let clean = clean.trim_matches('_');
    let clean = if clean.is_empty() { "tool" } else { clean };
    let fixed = "mcp__".len() + server.len() + "__".len();
    if fixed + clean.len() <= MAX_WIRE_LEN && clean == tool {
        return format!("mcp.{server}.{clean}");
    }
    let hash = short_hash(tool);
    let room = MAX_WIRE_LEN.saturating_sub(fixed + hash.len() + 1);
    let head: String = clean.chars().take(room).collect();
    format!("mcp.{server}.{}-{hash}", head.trim_end_matches('_'))
}

/// Server and tool of a registry name, when it is an MCP name.
pub fn split(name: &str) -> Option<(&str, &str)> {
    name.strip_prefix("mcp.")?.split_once('.')
}

fn short_hash(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    digest[..3].iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::{split, tool_name};

    #[test]
    fn names_are_prefixed_cleaned_and_bounded() {
        assert_eq!(tool_name("fs", "read_file"), "mcp.fs.read_file");
        let odd = tool_name("fs", "files/read.v2__x");
        assert!(odd.starts_with("mcp.fs.files_read_v2_x-"), "{odd}");
        assert!(!odd["mcp.".len()..].replace('.', "").contains("__"));
        assert_ne!(odd, tool_name("fs", "files/read.v2_x"));
        let long = tool_name("server", &"a".repeat(100));
        assert!(long.replace('.', "__").len() <= 64, "{long}");
        assert_eq!(long, tool_name("server", &"a".repeat(100)));
        assert_eq!(split("mcp.fs.read_file"), Some(("fs", "read_file")));
        assert_eq!(split("time.now"), None);
    }
}
