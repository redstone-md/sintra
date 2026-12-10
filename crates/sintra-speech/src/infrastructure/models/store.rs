//! The model directory and the manifests that make installs verifiable.
//!
//! Archives are deleted after unpacking to save SD-card space, so each model
//! directory gets a manifest with the archive's pinned hash and the SHA-256 of
//! every kept file. `verify` compares against it.

use crate::domain::catalog::ModelSpec;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};

/// Manifest file name inside each model directory.
pub const MANIFEST: &str = ".sintra-model.json";

/// What was installed, written after the archive's hash matched the catalog.
#[derive(Debug, Serialize, Deserialize)]
pub struct Manifest {
    /// Catalog name.
    pub name: String,
    /// SHA-256 of the downloaded archive.
    pub sha256: String,
    /// SHA-256 of each file, by path relative to the model directory.
    pub files: BTreeMap<String, String>,
}

/// Result of a successful verification.
#[derive(Debug, Clone, Copy)]
pub struct Verified {
    /// Files checked.
    pub files: usize,
    /// Bytes hashed.
    pub bytes: u64,
}

/// The models directory.
#[derive(Debug, Clone)]
pub struct ModelStore {
    root: PathBuf,
}

impl ModelStore {
    /// A store rooted at `root`; nothing is created until a download.
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }

    /// The models directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Where a model is (or would be) installed.
    pub fn dir(&self, spec: &ModelSpec) -> PathBuf {
        self.root.join(spec.dir)
    }

    /// Whether a model was fully installed.
    pub fn is_installed(&self, spec: &ModelSpec) -> bool {
        self.dir(spec).join(MANIFEST).is_file()
    }

    /// Writes the manifest of a freshly unpacked model directory.
    pub fn write_manifest(dir: &Path, spec: &ModelSpec) -> std::io::Result<()> {
        let mut files = BTreeMap::new();
        for path in walk(dir)? {
            let relative = path.strip_prefix(dir).unwrap_or(&path);
            files.insert(relative.display().to_string(), sha256_file(&path)?.0);
        }
        let manifest = Manifest {
            name: spec.name.into(),
            sha256: spec.sha256.into(),
            files,
        };
        let text = serde_json::to_string_pretty(&manifest).map_err(std::io::Error::other)?;
        std::fs::write(dir.join(MANIFEST), text)
    }

    /// Re-hashes every file of an installed model against its manifest.
    pub fn verify(&self, spec: &ModelSpec) -> Result<Verified, String> {
        let dir = self.dir(spec);
        let text =
            std::fs::read_to_string(dir.join(MANIFEST)).map_err(|_| "not installed".to_string())?;
        let manifest: Manifest =
            serde_json::from_str(&text).map_err(|e| format!("manifest is damaged: {e}"))?;
        if manifest.sha256 != spec.sha256 {
            return Err(
                "installed from a different archive than this version pins; download it again"
                    .into(),
            );
        }
        let mut verified = Verified { files: 0, bytes: 0 };
        for (relative, expected) in &manifest.files {
            let (actual, bytes) =
                sha256_file(&dir.join(relative)).map_err(|e| format!("{relative}: {e}"))?;
            if &actual != expected {
                return Err(format!("{relative} has changed"));
            }
            verified.files += 1;
            verified.bytes += bytes;
        }
        if verified.files == 0 {
            return Err("manifest lists no files".into());
        }
        Ok(verified)
    }
}

/// SHA-256 of a file in lower-case hex, and its size.
pub fn sha256_file(path: &Path) -> std::io::Result<(String, u64)> {
    let mut file = std::fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    let mut total = 0u64;
    loop {
        let n = file.read(&mut buffer)?;
        if n == 0 {
            break;
        }
        hasher.update(&buffer[..n]);
        total += n as u64;
    }
    Ok((hex(&hasher.finalize()), total))
}

/// Lower-case hex of a digest.
pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// Regular files under `dir`, recursively, without the manifest.
fn walk(dir: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    let mut pending = vec![dir.to_path_buf()];
    while let Some(current) = pending.pop() {
        for entry in std::fs::read_dir(&current)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            if kind.is_dir() {
                pending.push(entry.path());
            } else if kind.is_file() && entry.file_name() != MANIFEST {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::catalog;

    #[test]
    fn verify_notices_a_changed_file() {
        let root = tempfile::tempdir().unwrap();
        let store = ModelStore::new(root.path().to_path_buf());
        let spec = catalog::find("silero-vad").unwrap();
        let dir = store.dir(spec);
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("silero_vad.onnx"), b"weights").unwrap();
        std::fs::write(dir.join("sub/data"), b"phonemes").unwrap();
        assert!(!store.is_installed(spec));
        ModelStore::write_manifest(&dir, spec).unwrap();
        assert!(store.is_installed(spec));
        assert_eq!(store.verify(spec).unwrap().files, 2);
        std::fs::write(dir.join("sub/data"), b"tampered").unwrap();
        assert!(store.verify(spec).unwrap_err().contains("sub/data"));
    }
}
