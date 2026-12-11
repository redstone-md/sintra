//! Once a second: read the load, write the gauges into their series and
//! tick the live feed. Runs on its own thread, because reading `/proc` is
//! blocking work the async runtime should not wait on.

use crate::application::clock::now_secs;
use crate::application::hub::Hub;
use crate::application::registry::Registry;
use crate::domain::key::SeriesKey;
use crate::domain::load::{LoadSample, LoadSource};
use std::collections::BTreeSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Time between readings.
const PERIOD: Duration = Duration::from_secs(1);

/// Samples load into a registry.
pub struct Sampler {
    registry: Arc<Registry>,
    hub: Arc<Hub>,
    source: Box<dyn LoadSource>,
    /// Groups seen before, set to zero when they go away so a finished
    /// ffmpeg does not show its last reading forever.
    groups: BTreeSet<&'static str>,
}

impl Sampler {
    /// A sampler reading `source`.
    pub fn new(registry: Arc<Registry>, hub: Arc<Hub>, source: Box<dyn LoadSource>) -> Self {
        Self {
            registry,
            hub,
            source,
            groups: BTreeSet::new(),
        }
    }

    /// Starts the sampling thread; it runs for the life of the process.
    pub fn spawn(mut self) -> std::io::Result<()> {
        std::thread::Builder::new()
            .name("sintra-metrics".into())
            .spawn(move || {
                loop {
                    let started = Instant::now();
                    self.step();
                    let spent = started.elapsed();
                    // The sampler's own cost, so its overhead stays visible.
                    metrics::histogram!("metrics.sample_us").record(spent.as_micros() as f64);
                    std::thread::sleep(PERIOD.saturating_sub(spent));
                }
            })
            .map(|_| ())
    }

    /// One reading.
    pub fn step(&mut self) {
        let sample = self.source.sample();
        self.write(&sample);
        let now = now_secs();
        self.registry.sample_gauges(now);
        self.hub.tick(now);
    }

    fn write(&mut self, sample: &LoadSample) {
        let set = |name: &str, value: f64| self.registry.gauge(&SeriesKey::new(name)).set(value);
        set("system.cpu", sample.cpu);
        set("system.memory_used", sample.memory_used);
        set("system.memory_total", sample.memory_total);
        set("system.cores", sample.cores);
        if let Some((one, five)) = sample.load {
            set("system.load1", one);
            set("system.load5", five);
        }
        let seen: BTreeSet<&'static str> = sample.groups.iter().map(|g| g.group).collect();
        for gone in self.groups.difference(&seen) {
            for name in [
                "process.cpu",
                "process.rss",
                "process.count",
                "process.threads",
            ] {
                self.process_gauge(name, gone, 0.0);
            }
        }
        for group in &sample.groups {
            self.process_gauge("process.cpu", group.group, group.cpu);
            self.process_gauge("process.rss", group.group, group.rss);
            self.process_gauge("process.count", group.group, group.processes);
            self.process_gauge("process.threads", group.group, group.threads);
        }
        self.groups.extend(seen);
    }

    fn process_gauge(&self, name: &str, group: &str, value: f64) {
        let key = SeriesKey::new(name).with("process", group);
        self.registry.gauge(&key).set(value);
    }
}
