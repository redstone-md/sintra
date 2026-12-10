//! Models per preset, fetched on demand and cached.

use crate::domain::chatgpt::chatgpt_models;
use crate::domain::error::CatalogError;
use crate::domain::model::{ModelInfo, ModelList, ProviderModels, find_model};
use crate::domain::preset::ProviderPreset;
use sintra_config::ProviderKind;
use std::sync::{Arc, PoisonError};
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
    fetched_at: u64,
}

#[derive(Default)]
struct State {
    snapshot: Option<Snapshot>,
    /// No fetch before this moment: after a success it is the end of the TTL,
    /// after a failure the end of the retry pause.
    next_fetch: Option<Instant>,
    /// The last failure, returned while paused with nothing cached.
    last_error: Option<CatalogError>,
}

/// Serves preset models from a [`ModelSource`], refetching after `ttl`. When a
/// refetch fails, the stale copy is served, because a slightly old list beats
/// none on a Pi without internet, and the next attempt waits `retry`.
pub struct ModelCatalog {
    source: Box<dyn ModelSource>,
    ttl: Duration,
    retry: Duration,
    state: Mutex<State>,
    /// The last good copy, readable while a fetch holds `state`.
    latest: std::sync::Mutex<Option<Arc<ProviderModels>>>,
}

impl ModelCatalog {
    /// Default cache lifetime.
    pub const DEFAULT_TTL: Duration = Duration::from_secs(6 * 60 * 60);
    /// Pause after a failed fetch.
    pub const DEFAULT_RETRY: Duration = Duration::from_secs(60);

    /// Creates a catalogue over `source`.
    pub fn new(source: Box<dyn ModelSource>, ttl: Duration) -> Self {
        Self::with_retry(source, ttl, Self::DEFAULT_RETRY)
    }

    /// Creates a catalogue with a custom pause after failures.
    pub fn with_retry(source: Box<dyn ModelSource>, ttl: Duration, retry: Duration) -> Self {
        Self {
            source,
            ttl,
            retry,
            state: Mutex::new(State::default()),
            latest: std::sync::Mutex::new(None),
        }
    }

    /// Model `model` of preset `preset_id` from the copy already fetched,
    /// without waiting for the network; `None` before the first fetch.
    pub fn cached(&self, preset_id: &str, model: &str) -> Option<ModelInfo> {
        let preset = ProviderPreset::find(preset_id)?;
        if preset.kind == ProviderKind::Chatgpt {
            return find_model(&chatgpt_models(), model).cloned();
        }
        let provider = preset.models_dev?;
        let latest = self
            .latest
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()?;
        find_model(latest.get(provider)?, model).cloned()
    }

    /// Fetches the catalogue when it is due: not while a fresh copy is
    /// cached or during the pause after a failure.
    pub async fn refresh(&self) {
        // A failure is logged by the fetch and retried after the pause.
        let _ = self.snapshot().await;
    }

    /// Models of a preset, newest first.
    pub async fn models(&self, preset_id: &str) -> Result<ModelList, CatalogError> {
        let preset = ProviderPreset::find(preset_id)
            .ok_or_else(|| CatalogError::UnknownPreset(preset_id.to_owned()))?;
        if preset.kind == ProviderKind::Chatgpt {
            return Ok(ModelList {
                source: "curated",
                fetched_at: None,
                models: chatgpt_models(),
            });
        }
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
        // Held across the fetch so concurrent requests share one download; the
        // waiters then find the fresh state, or the retry pause, and return.
        let mut state = self.state.lock().await;
        let due = state.next_fetch.is_none_or(|at| Instant::now() >= at);
        if due {
            let ids: Vec<&str> = crate::PRESETS.iter().filter_map(|p| p.models_dev).collect();
            match self.source.fetch(&ids).await {
                Ok(models) => {
                    let models = Arc::new(models);
                    *self.latest.lock().unwrap_or_else(PoisonError::into_inner) =
                        Some(models.clone());
                    state.snapshot = Some(Snapshot {
                        models,
                        fetched_at: unix_now(),
                    });
                    state.next_fetch = Some(Instant::now() + self.ttl);
                    state.last_error = None;
                }
                Err(error) => {
                    tracing::warn!(%error, "model catalogue fetch failed");
                    state.next_fetch = Some(Instant::now() + self.retry);
                    state.last_error = Some(error);
                }
            }
        }
        match (&state.snapshot, &state.last_error) {
            (Some(snap), _) => Ok((snap.models.clone(), snap.fetched_at)),
            (None, Some(error)) => Err(error.clone()),
            (None, None) => Err(CatalogError::Unavailable("not fetched yet".into())),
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
    use std::sync::Arc;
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
        let source = Box::new(Flaky(AtomicUsize::new(0)));
        let catalog = ModelCatalog::with_retry(source, Duration::ZERO, Duration::ZERO);
        let first = catalog.models("groq").await.unwrap();
        assert_eq!(first.models[0].id, "new");
        let stale = catalog.models("groq").await.unwrap();
        assert_eq!(stale.models.len(), 2);
        let cached = catalog.cached("groq", "new").unwrap();
        assert_eq!(cached.context, Some(131_072));
        assert!(catalog.cached("groq", "missing").is_none());
        assert_eq!(catalog.models("ollama").await.unwrap().source, "none");
        assert_eq!(catalog.models("chatgpt").await.unwrap().source, "curated");
        assert!(matches!(
            catalog.models("nope").await,
            Err(CatalogError::UnknownPreset(_))
        ));
    }

    #[tokio::test]
    async fn a_failure_pauses_fetching_instead_of_retrying_every_request() {
        let calls = Arc::new(AtomicUsize::new(0));
        let catalog = ModelCatalog::new(Box::new(Down(calls.clone())), Duration::ZERO);
        for _ in 0..3 {
            assert!(catalog.models("groq").await.is_err());
        }
        assert_eq!(calls.load(Ordering::SeqCst), 1);
    }

    struct Down(Arc<AtomicUsize>);

    #[async_trait::async_trait]
    impl ModelSource for Down {
        async fn fetch(&self, _: &[&str]) -> Result<ProviderModels, CatalogError> {
            self.0.fetch_add(1, Ordering::SeqCst);
            Err(CatalogError::Unavailable("offline".into()))
        }
    }
}
