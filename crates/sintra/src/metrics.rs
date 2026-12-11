//! Metrics for `sintra serve`: the store every `metrics` macro records
//! into, the live feed, and the sampler of process and system load.

use sintra_config::MetricsConfig;
use sintra_gateway::MetricsService;
use sintra_metrics::domain::load::{LoadSample, LoadSource};
use sintra_metrics::{Hub, ProcessLoad, Registry, RegistryRecorder, Sampler};

/// Starts recording per `[metrics]` and returns what the gateway serves.
pub fn start(config: &MetricsConfig) -> MetricsService {
    if !config.enabled {
        return MetricsService::disabled();
    }
    let registry = Registry::new(config.retention_hours);
    if RegistryRecorder::new(registry.clone()).install().is_err() {
        tracing::warn!("a metrics recorder was already installed; metrics stay empty");
    }
    let hub = Hub::new();
    hub.install();
    let source: Box<dyn LoadSource> = match ProcessLoad::new() {
        Some(load) => Box::new(load),
        None => {
            tracing::warn!("cannot read process load on this system");
            Box::new(NoLoad)
        }
    };
    if let Err(error) = Sampler::new(registry.clone(), hub.clone(), source).spawn() {
        tracing::warn!(%error, "cannot start the metrics sampler");
    }
    MetricsService::new(registry, hub, config.prometheus)
}

/// Where load cannot be read: the feed still ticks for the latencies.
struct NoLoad;

impl LoadSource for NoLoad {
    fn sample(&mut self) -> LoadSample {
        LoadSample::default()
    }
}
