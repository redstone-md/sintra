//! Reads and atomically replaces `manifest.json`.

use crate::domain::manifest::Manifest;
use std::path::Path;

/// File name of the manifest in a recording's folder.
pub const MANIFEST: &str = "manifest.json";

/// Writes the manifest of the recording in `dir`, replacing the old one in
/// one rename so a crash never leaves half a file.
pub fn save(dir: &Path, manifest: &Manifest) -> std::io::Result<()> {
    let text = serde_json::to_vec_pretty(manifest).map_err(std::io::Error::other)?;
    let partial = dir.join(format!("{MANIFEST}.partial"));
    std::fs::write(&partial, text)?;
    std::fs::rename(partial, dir.join(MANIFEST))
}

/// The manifest of the recording in `dir`.
pub fn load(dir: &Path) -> std::io::Result<Manifest> {
    let text = std::fs::read(dir.join(MANIFEST))?;
    serde_json::from_slice(&text).map_err(std::io::Error::other)
}
