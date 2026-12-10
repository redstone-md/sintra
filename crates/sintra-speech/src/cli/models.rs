//! `sintra-speech models list|download|verify`.

use crate::domain::catalog::{self, ModelSpec};
use crate::domain::settings::Settings;
use crate::infrastructure::models::download;
use crate::infrastructure::models::store::ModelStore;
use anyhow::bail;
use std::time::Duration;

/// Prints the catalog with install state; `*` marks the models in use.
pub fn list(settings: &Settings) -> anyhow::Result<()> {
    let store = ModelStore::new(settings.models_dir.clone());
    let used = settings.models();
    println!("models dir: {}", store.root().display());
    for spec in catalog::all() {
        let mark = if used.iter().any(|u| u.name == spec.name) {
            "*"
        } else {
            " "
        };
        let state = if store.is_installed(spec) {
            "installed"
        } else {
            "-"
        };
        let locale = spec
            .locale
            .map_or("--".to_string(), |l| format!("{l:?}").to_lowercase());
        println!(
            "{mark} {:<26} {:<4} {locale:<2} {:>6.1} MB  {:<9}  {}",
            spec.name,
            spec.kind.label(),
            spec.size as f64 / 1e6,
            state,
            spec.licence
        );
    }
    Ok(())
}

/// Downloads the named models, or every model in use.
pub fn download(settings: &Settings, names: &[String]) -> anyhow::Result<()> {
    let specs = select(settings, names)?;
    let store = ModelStore::new(settings.models_dir.clone());
    install_tls_provider();
    let client = reqwest::Client::builder()
        .user_agent(concat!("sintra-speech/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(20))
        .build()?;
    super::runtime()?.block_on(async {
        let mut fetched = Vec::new();
        for spec in specs {
            // Speakers of one multi-speaker model share its download.
            if fetched.contains(&spec.dir) {
                continue;
            }
            fetched.push(spec.dir);
            println!(
                "downloading {} ({:.1} MB)",
                spec.name,
                spec.size as f64 / 1e6
            );
            download::install(&client, &store, spec).await?;
            println!("installed {} in {}", spec.name, store.dir(spec).display());
        }
        Ok(())
    })
}

/// Re-hashes the named models, or every model in use; fails if any differs.
pub fn verify(settings: &Settings, names: &[String]) -> anyhow::Result<()> {
    let store = ModelStore::new(settings.models_dir.clone());
    let mut failed = 0;
    for spec in select(settings, names)? {
        match store.verify(spec) {
            Ok(v) => println!(
                "ok   {:<26} {} files, {:.1} MB",
                spec.name,
                v.files,
                v.bytes as f64 / 1e6
            ),
            Err(e) => {
                failed += 1;
                println!("FAIL {:<26} {e}", spec.name);
            }
        }
    }
    if failed > 0 {
        bail!("{failed} model(s) failed verification");
    }
    Ok(())
}

fn select(settings: &Settings, names: &[String]) -> anyhow::Result<Vec<&'static ModelSpec>> {
    if names.is_empty() {
        println!("profile {:?}", settings.profile);
        return Ok(settings.models());
    }
    names
        .iter()
        .map(|n| {
            catalog::find(n).ok_or_else(|| {
                anyhow::anyhow!("unknown model {n:?}; see `sintra-speech models list`")
            })
        })
        .collect()
}

/// reqwest is built without a default crypto provider (ADR 0006): install ring.
fn install_tls_provider() {
    #[allow(deprecated)]
    let provider = rustls::crypto::ring::default_provider();
    // A second call finds it installed, which is fine.
    let _ = provider.install_default();
}
