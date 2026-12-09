//! Models per preset, fetched on demand and cached.

use crate::domain::error::CatalogError;
use crate::domain::model::{ModelList, ProviderModels};
use crate::domain::preset::ProviderPreset;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::Mutex;

/// Where the catalogue comes from.
#[async_trait::async_trait]
pub trait ModelSource: Send + Sync {
    /// Fetches models for the given catalogue provider ids.
    async fn fetch(&self, providers: &[&str]) -> Result<ProviderModels, CatalogError>;
}

struct Snapshot {
    models: Arc<ProviderModels>,
    fetched: Instant,
    fetched_at: u64,
}

/// Serves preset models from a [`ModelSource`], refetching after `ttl`. When a
/// refetch fails, the stale copy is served, because a slightly old list beats
/// none on a Pi without internet.
pub struct ModelCatalog {
    source: Box<dyn ModelSource>,
    ttl: Duration,
    snapshot: Mutex<Option<Snapshot>>,
}

impl ModelCatalog {
    /// Default cache lifetime.
    pub const DEFAULT_TTL: Duration = Duration::from_secs(6 * 60 * 60);

    /// Creates a catalogue over `source`.
    pub fn new(source: Box<dyn ModelSource>, ttl: Duration) -> Self {
        Self {
            source,
            ttl,
            snapshot: Mutex::new(None),
        }
    }

    /// Models of a preset, newest first.
    pub async fn models(&self, preset_id: &str) -> Result<ModelList, CatalogError> {
        let preset = ProviderPreset::find(preset_id)
            .ok_or_else(|| CatalogError::UnknownPreset(preset_id.to_owned()))?;
        let Some(provider) = preset.models_dev else {
            return Ok(ModelList {
                source: "none",
                fetched_at: None,
                models: Vec::new(),
            });
        };
        let (models, fetched_at) = self.snapshot().await?;
        let mut list = models.get(provider).cloned().unwrap_or_default();
        list.sort_by(|a, b| b.release_date.cmp(&a.release_date).then(a.id.cmp(&b.id)));
        Ok(ModelList {
            source: "models.dev",
            fetched_at: Some(fetched_at),
            models: list,
        })
    }

    async fn snapshot(&self) -> Result<(Arc<ProviderModels>, u64), CatalogError> {
        // Held across the fetch so concurrent requests share one download.
        let mut guard = self.snapshot.lock().await;
        if let Some(snap) = guard.as_ref()
            && snap.fetched.elapsed() < self.ttl
        {
            return Ok((snap.models.clone(), snap.fetched_at));
        }
        let ids: Vec<&str> = crate::PRESETS.iter().filter_map(|p| p.models_dev).collect();
        match self.source.fetch(&ids).await {
            Ok(models) => {
                let snap = Snapshot {
                    models: Arc::new(models),
                    fetched: Instant::now(),
                    fetched_at: unix_now(),
                };
                let result = (snap.models.clone(), snap.fetched_at);
                *guard = Some(snap);
                Ok(result)
            }
            Err(error) => match guard.as_ref() {
                Some(stale) => {
                    tracing::warn!(%error, "model catalogue refresh failed, serving the cached copy");
                    Ok((stale.models.clone(), stale.fetched_at))
                }
                None => Err(error),
            },
        }
    }
}

fn unix_now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

#[cfg(test)]
mod tests {
    use super::{ModelCatalog, ModelSource};
    use crate::domain::error::CatalogError;
    use crate::domain::model::{ModelInfo, ProviderModels};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::time::Duration;

    struct Flaky(AtomicUsize);

    #[async_trait::async_trait]
    impl ModelSource for Flaky {
        async fn fetch(&self, _: &[&str]) -> Result<ProviderModels, CatalogError> {
            if self.0.fetch_add(1, Ordering::SeqCst) > 0 {
                return Err(CatalogError::Unavailable("offline".into()));
            }
            let model = |id: &str, date: &str| ModelInfo {
                id: id.into(),
                name: id.into(),
                family: None,
                tool_call: true,
                reasoning: false,
                attachment: false,
                input: vec!["text".into()],
                output: vec!["text".into()],
                context: Some(131_072),
                output_limit: None,
                cost_input: Some(0.0),
                cost_output: Some(0.0),
                free: true,
                open_weights: true,
                status: None,
                knowledge: None,
                release_date: Some(date.into()),
            };
            let models = vec![model("old", "2025-01-01"), model("new", "2026-01-01")];
            Ok(ProviderModels::from([("groq".to_owned(), models)]))
        }
    }

    #[tokio::test]
    async fn models_come_newest_first_and_survive_an_outage() {
        let catalog = ModelCatalog::new(Box::new(Flaky(AtomicUsize::new(0))), Duration::ZERO);
        let first = catalog.models("groq").await.unwrap();
        assert_eq!(first.models[0].id, "new");
        let stale = catalog.models("groq").await.unwrap();
        assert_eq!(stale.models.len(), 2);
        assert_eq!(catalog.models("ollama").await.unwrap().source, "none");
        assert!(matches!(
            catalog.models("nope").await,
            Err(CatalogError::UnknownPreset(_))
        ));
    }
}
