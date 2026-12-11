//! Reading recording folders, their sizes, and closing one a crash left
//! open from the files themselves.

use crate::application::session::LAYERS_DIR;
use crate::domain::layer::LayerKey;
use crate::domain::manifest::{FileEntry, LayerEntry, Manifest, RecordingStatus, StopReason};
use crate::domain::pcm::millis;
use crate::infrastructure::manifest_file;
use crate::infrastructure::ogg_opus::playable_samples;
use crate::infrastructure::track_file::file_size;
use jiff::SignedDuration;
use std::path::{Path, PathBuf};

/// A recording's folder and manifest.
pub(crate) struct Folder {
    pub dir: PathBuf,
    pub manifest: Manifest,
}

/// The recording in `dir`, when it has a readable manifest.
pub(crate) fn read(dir: &Path) -> Option<Folder> {
    let manifest = manifest_file::load(dir).ok()?;
    Some(Folder {
        dir: dir.to_path_buf(),
        manifest,
    })
}

/// Every recording under `root`; folders without a manifest are skipped.
pub(crate) fn read_all(root: &Path) -> Vec<Folder> {
    let Ok(entries) = std::fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_ok_and(|t| t.is_dir()))
        .filter_map(|e| read(&e.path()))
        .collect()
}

/// Bytes of every file under `dir`.
pub(crate) fn folder_bytes(dir: &Path) -> u64 {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| match entry.file_type() {
            Ok(kind) if kind.is_dir() => folder_bytes(&entry.path()),
            Ok(_) => entry.metadata().map(|m| m.len()).unwrap_or(0),
            Err(_) => 0,
        })
        .sum()
}

/// Marks a recording that was never finalized as interrupted. Its length
/// is what the mix still plays; layers that started after the last saved
/// manifest are found by their files.
pub(crate) fn close(folder: &Folder) {
    let mut manifest = folder.manifest.clone();
    let dir = &folder.dir;
    for file in layer_files(dir) {
        let id = file.trim_end_matches(".opus");
        let known = manifest.layers.iter().any(|l| l.id == id);
        if let (false, Some(key)) = (known, LayerKey::parse(id)) {
            manifest.layers.push(LayerEntry {
                id: key.id(),
                kind: key.kind(),
                label: key.default_label(),
                user: match key {
                    LayerKey::Speaker(user) => Some(user.to_string()),
                    _ => None,
                },
                person: None,
                audio: FileEntry {
                    file: format!("{LAYERS_DIR}/{file}"),
                    peaks: format!("{LAYERS_DIR}/{id}.peaks"),
                    bytes: 0,
                },
                voiced_ms: 0,
            });
        }
    }
    for layer in &mut manifest.layers {
        layer.audio.bytes = file_size(&dir.join(&layer.audio.file));
    }
    manifest.mix.bytes = file_size(&dir.join(&manifest.mix.file));
    manifest.duration_ms = millis(playable_samples(&dir.join(&manifest.mix.file)));
    manifest.status = RecordingStatus::Interrupted;
    manifest.stop_reason = Some(StopReason::Crashed);
    let duration = SignedDuration::from_millis(manifest.duration_ms as i64);
    manifest.ended_at = manifest.started_at.checked_add(duration).ok();
    match manifest_file::save(dir, &manifest) {
        Ok(()) => tracing::info!(recording = %manifest.id, "closed a recording left open"),
        Err(error) => {
            tracing::warn!(recording = %manifest.id, %error, "cannot close a recording left open")
        }
    }
}

/// Names of the `.opus` files in a recording's layers folder.
fn layer_files(dir: &Path) -> Vec<String> {
    let Ok(entries) = std::fs::read_dir(dir.join(LAYERS_DIR)) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(Result::ok)
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| name.ends_with(".opus"))
        .collect();
    names.sort();
    names
}
