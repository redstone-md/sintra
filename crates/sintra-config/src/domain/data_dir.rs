//! Where Sintra keeps what it downloads, such as models and sounds.

use std::path::{Path, PathBuf};

/// `configured` beside the configuration at `config_path`; unset:
/// `$XDG_DATA_HOME/sintra/<name>`, else `~/.local/share/sintra/<name>`, else
/// `<name>` in the working directory.
pub fn data_path(config_path: &Path, configured: Option<&Path>, name: &str) -> PathBuf {
    if let Some(dir) = configured {
        let base = config_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        return base.join(dir);
    }
    let data = std::env::var_os("XDG_DATA_HOME")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")));
    match data {
        Some(dir) => dir.join("sintra").join(name),
        None => PathBuf::from(name),
    }
}
