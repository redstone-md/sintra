//! Default skill directories.

use std::path::PathBuf;

/// `$XDG_DATA_HOME/sintra/skills`, or `~/.local/share/sintra/skills`.
pub fn user_skills_dir() -> Option<PathBuf> {
    let non_empty = |name: &str| std::env::var_os(name).filter(|v| !v.is_empty());
    let data = non_empty("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| non_empty("HOME").map(|home| PathBuf::from(home).join(".local/share")))?;
    Some(data.join("sintra").join("skills"))
}
