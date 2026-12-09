//! Replaces a file in one step, so a crash never leaves half a configuration.

use std::fs::Permissions;
use std::io::Write;
use std::path::Path;

/// Writes `contents` to a temporary file beside `path`, then renames it over
/// `path`. On Unix the new file gets `mode`, or the old file's mode, or 0644;
/// elsewhere it keeps the old file's permissions.
pub(crate) fn write_atomic(path: &Path, contents: &str, mode: Option<u32>) -> std::io::Result<()> {
    let dir = match path.parent() {
        Some(parent) if !parent.as_os_str().is_empty() => parent,
        _ => Path::new("."),
    };
    let mut file = tempfile::NamedTempFile::new_in(dir)?;
    file.write_all(contents.as_bytes())?;
    file.as_file().sync_all()?;
    if let Some(permissions) = permissions(path, mode) {
        file.as_file().set_permissions(permissions)?;
    }
    file.persist(path).map_err(|e| e.error)?;
    Ok(())
}

#[cfg(unix)]
fn permissions(path: &Path, mode: Option<u32>) -> Option<Permissions> {
    use std::os::unix::fs::PermissionsExt;
    let existing = std::fs::metadata(path).ok().map(|m| m.permissions().mode());
    Some(Permissions::from_mode(
        mode.or(existing).unwrap_or(0o644) & 0o777,
    ))
}

#[cfg(not(unix))]
fn permissions(path: &Path, _mode: Option<u32>) -> Option<Permissions> {
    std::fs::metadata(path).ok().map(|m| m.permissions())
}
