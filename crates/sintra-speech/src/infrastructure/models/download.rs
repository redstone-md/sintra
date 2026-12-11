//! Downloads a model, checks its pinned SHA-256 and unpacks it.
//!
//! The download goes to `.staging/` inside the models directory and the model
//! directory is replaced only after the hash matched and the archive unpacked,
//! so an interrupted download never leaves a half-installed model behind.

use crate::domain::catalog::{Layout, ModelSpec, RemoteFile};
use crate::infrastructure::models::store::{ModelStore, hex};
use anyhow::{Context, bail};
use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use std::path::{Component, Path, PathBuf};
use tokio::io::AsyncWriteExt;

/// Downloads and installs one model, replacing an existing install.
pub async fn install(
    client: &reqwest::Client,
    store: &ModelStore,
    spec: &'static ModelSpec,
) -> anyhow::Result<()> {
    let staging = store.root().join(".staging");
    tokio::fs::create_dir_all(&staging)
        .await
        .with_context(|| format!("cannot create {}", staging.display()))?;
    if let Layout::Files(files) = spec.layout {
        return install_files(client, store, spec, files).await;
    }
    let part = staging.join(format!("{}.part", spec.name));
    let pin = RemoteFile {
        path: spec.dir,
        url: spec.url,
        sha256: spec.sha256,
        size: spec.size,
    };
    fetch(client, &pin, &part).await?;
    let store = store.clone();
    let unpack_part = part.clone();
    tokio::task::spawn_blocking(move || unpack(&store, spec, &unpack_part)).await??;
    tokio::fs::remove_file(&part).await.ok();
    Ok(())
}

/// Fetches every file of a [`Layout::Files`] model into a temporary
/// directory and swaps it in once all hashes matched.
async fn install_files(
    client: &reqwest::Client,
    store: &ModelStore,
    spec: &'static ModelSpec,
    files: &[RemoteFile],
) -> anyhow::Result<()> {
    let temporary = store.root().join(".staging").join(spec.dir);
    if temporary.exists() {
        tokio::fs::remove_dir_all(&temporary).await?;
    }
    for file in files {
        let destination = temporary.join(file.path);
        if let Some(parent) = destination.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        fetch(client, file, &destination).await?;
    }
    let store = store.clone();
    tokio::task::spawn_blocking(move || swap_in(&store, spec, &temporary)).await?
}

/// Streams a file to `part`, hashing on the way, and refuses a mismatch.
async fn fetch(client: &reqwest::Client, pin: &RemoteFile, part: &Path) -> anyhow::Result<()> {
    let response = client
        .get(pin.url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .with_context(|| format!("cannot download {}", pin.url))?;
    let mut file = tokio::fs::File::create(part).await?;
    let mut hasher = Sha256::new();
    let mut body = response.bytes_stream();
    let (mut received, mut reported) = (0u64, 0u64);
    while let Some(chunk) = body.next().await {
        let chunk = chunk.with_context(|| format!("download of {} was cut off", pin.url))?;
        hasher.update(&chunk);
        file.write_all(&chunk).await?;
        received += chunk.len() as u64;
        if received * 10 / pin.size.max(1) > reported {
            reported = received * 10 / pin.size.max(1);
            tracing::info!(file = pin.path, "{}%", (reported * 10).min(100));
        }
    }
    file.flush().await?;
    let actual = hex(&hasher.finalize());
    if actual != pin.sha256 {
        tokio::fs::remove_file(part).await.ok();
        bail!(
            "{} has SHA-256 {actual}, expected {}; refusing it",
            pin.url,
            pin.sha256
        );
    }
    Ok(())
}

/// Unpacks into a temporary directory, writes the manifest and swaps it in.
fn unpack(store: &ModelStore, spec: &ModelSpec, part: &Path) -> anyhow::Result<()> {
    let temporary = store.root().join(".staging").join(spec.dir);
    if temporary.exists() {
        std::fs::remove_dir_all(&temporary)?;
    }
    std::fs::create_dir_all(&temporary)?;
    if spec.is_archive() {
        extract(spec, part, &temporary)?;
    } else {
        let Layout::Single(file) = spec.layout else {
            bail!("{} is a single file but its layout is not", spec.name);
        };
        std::fs::copy(part, temporary.join(file))?;
    }
    swap_in(store, spec, &temporary)
}

/// Writes the manifest of an unpacked model and moves it into place.
fn swap_in(store: &ModelStore, spec: &ModelSpec, temporary: &Path) -> anyhow::Result<()> {
    let target = store.dir(spec);
    ModelStore::write_manifest(temporary, spec)?;
    if target.exists() {
        std::fs::remove_dir_all(&target)?;
    }
    std::fs::rename(temporary, &target)
        .with_context(|| format!("cannot move the model into {}", target.display()))?;
    Ok(())
}

/// Extracts the kept regular files of a `.tar.bz2` or `.zip` archive.
/// Entries outside the model's top-level directory, with `..`, or of other
/// types are skipped.
fn extract(spec: &ModelSpec, archive: &Path, into: &Path) -> anyhow::Result<()> {
    let file = std::fs::File::open(archive)?;
    if spec.url.ends_with(".zip") {
        return extract_zip(spec, file, into);
    }
    let mut tar = tar::Archive::new(bzip2::read::BzDecoder::new(file));
    let mut kept = 0usize;
    for entry in tar.entries()? {
        let mut entry = entry?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let Some(relative) = inside(&entry.path()?, spec.dir) else {
            continue;
        };
        if !spec.keeps(&relative.to_string_lossy()) {
            continue;
        }
        let destination = into.join(&relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        entry.unpack(&destination)?;
        kept += 1;
    }
    if kept == 0 {
        bail!(
            "the archive of {} has none of the expected files",
            spec.name
        );
    }
    Ok(())
}

fn extract_zip(spec: &ModelSpec, file: std::fs::File, into: &Path) -> anyhow::Result<()> {
    let mut zip = zip::ZipArchive::new(file)?;
    let mut kept = 0usize;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let Some(relative) = entry.enclosed_name().and_then(|p| inside(&p, spec.dir)) else {
            continue;
        };
        if !entry.is_file() || !spec.keeps(&relative.to_string_lossy()) {
            continue;
        }
        let destination = into.join(&relative);
        if let Some(parent) = destination.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::io::copy(&mut entry, &mut std::fs::File::create(&destination)?)?;
        kept += 1;
    }
    if kept == 0 {
        bail!(
            "the archive of {} has none of the expected files",
            spec.name
        );
    }
    Ok(())
}

/// The path below `top/`, if the entry is there and has only plain components.
/// A leading `./`, as some archives have, is skipped.
fn inside(path: &Path, top: &str) -> Option<PathBuf> {
    let mut components = path
        .components()
        .skip_while(|c| matches!(c, Component::CurDir));
    if components.next()? != Component::Normal(top.as_ref()) {
        return None;
    }
    let rest: PathBuf = components.collect();
    let plain = rest.components().all(|c| matches!(c, Component::Normal(_)));
    (plain && !rest.as_os_str().is_empty()).then_some(rest)
}

#[cfg(test)]
mod tests {
    use super::inside;
    use crate::domain::catalog::{self, Layout};
    use crate::infrastructure::models::store::hex;
    use sha2::{Digest, Sha256};
    use std::path::Path;

    /// A model fetched file by file pins the `sha256sum` listing of its files.
    #[test]
    fn file_by_file_models_pin_their_listing() {
        for spec in catalog::all() {
            let Layout::Files(files) = spec.layout else {
                continue;
            };
            let mut lines: Vec<String> = files
                .iter()
                .map(|f| format!("{}  {}\n", f.sha256, f.path))
                .collect();
            lines.sort_by(|a, b| a[66..].cmp(&b[66..]));
            assert_eq!(
                hex(&Sha256::digest(lines.concat())),
                spec.sha256,
                "{}",
                spec.name
            );
        }
    }

    #[test]
    fn only_plain_paths_below_the_model_directory_are_unpacked() {
        assert_eq!(
            inside(Path::new("voice/espeak-ng-data/ru_dict"), "voice").unwrap(),
            Path::new("espeak-ng-data/ru_dict")
        );
        assert_eq!(
            inside(Path::new("./voice/tokens.txt"), "voice").unwrap(),
            Path::new("tokens.txt")
        );
        assert!(inside(Path::new("voice/../etc/passwd"), "voice").is_none());
        assert!(inside(Path::new("other/file"), "voice").is_none());
        assert!(inside(Path::new("voice/"), "voice").is_none());
    }
}
