//! SHA-256 of a skill's files, recorded in `skills.lock`.

use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

/// A skill's files by relative path (`/`-separated).
pub type SkillFiles = BTreeMap<String, Vec<u8>>;

/// Hex SHA-256 over every file in path order: path, a zero byte, the
/// length as 8 little-endian bytes, the contents.
pub fn digest(files: &SkillFiles) -> String {
    let mut hasher = Sha256::new();
    for (path, contents) in files {
        hasher.update(path.as_bytes());
        hasher.update([0]);
        hasher.update((contents.len() as u64).to_le_bytes());
        hasher.update(contents);
    }
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Whether `path` is a plain relative path that stays inside the skill.
pub fn safe_relative(path: &str) -> bool {
    !path.is_empty()
        && !path.starts_with('/')
        && !path.contains('\\')
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}
