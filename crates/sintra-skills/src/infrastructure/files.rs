//! Reads and writes a skill directory.

use crate::domain::digest::{SkillFiles, safe_relative};
use crate::domain::error::SkillError;
use std::path::Path;

/// Deepest directory level read inside a skill.
const MAX_DEPTH: usize = 8;

/// Every file under `dir`, by relative path. Hidden entries (`.git`) and
/// links are skipped.
pub fn read_dir(dir: &Path) -> Result<SkillFiles, SkillError> {
    let mut files = SkillFiles::new();
    collect(dir, "", 0, &mut files)?;
    Ok(files)
}

fn collect(
    dir: &Path,
    prefix: &str,
    depth: usize,
    files: &mut SkillFiles,
) -> Result<(), SkillError> {
    if depth > MAX_DEPTH {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }
        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        let kind = entry.file_type()?;
        if kind.is_dir() {
            collect(&entry.path(), &relative, depth + 1, files)?;
        } else if kind.is_file() {
            files.insert(relative, std::fs::read(entry.path())?);
        }
    }
    Ok(())
}

/// Writes `files` as directory `target`, replacing it when `replace` is
/// set. The files go to a temporary directory beside it first, so a failed
/// write leaves the old skill in place.
pub fn write_dir(target: &Path, files: &SkillFiles, replace: bool) -> Result<(), SkillError> {
    let parent = target
        .parent()
        .ok_or_else(|| SkillError::Io("the skill directory has no parent".into()))?;
    std::fs::create_dir_all(parent)?;
    let staging = tempfile::Builder::new()
        .prefix(".install-")
        .tempdir_in(parent)?;
    for (relative, contents) in files {
        if !safe_relative(relative) {
            return Err(SkillError::Invalid(format!("unsafe path {relative}")));
        }
        let path = staging.path().join(relative);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, contents)?;
    }
    if target.exists() {
        if !replace {
            return Err(SkillError::AlreadyInstalled(
                target
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned(),
            ));
        }
        std::fs::remove_dir_all(target)?;
    }
    std::fs::rename(staging.keep(), target)?;
    Ok(())
}
