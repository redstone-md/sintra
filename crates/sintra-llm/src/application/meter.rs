//! Metrics of LLM calls per provider and model: time to the first token,
//! total time, tokens, errors and fallbacks, and the turn's LLM stage.

use crate::domain::error::ProviderError;
use crate::domain::provider::{Completion, Provider};
use sintra_metrics::{Activity, SpanGuard, Stage, Trace, emit};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::Instant;

/// One call to one provider, from the request to its outcome.
pub(crate) struct CallMeter {
    provider: String,
    model: String,
    started: Instant,
    first: OnceLock<Instant>,
    span: Mutex<Option<SpanGuard>>,
}

impl CallMeter {
    /// Starts timing a call to `provider`.
    pub fn start(provider: &dyn Provider) -> Self {
        let model = model_of(provider);
        metrics::gauge!("llm.in_flight").increment(1.0);
        let label = format!("{}/{}", provider.name(), model);
        Self {
            provider: provider.name().to_owned(),
            model,
            started: Instant::now(),
            first: OnceLock::new(),
            span: Mutex::new(Trace::current().map(|t| t.span(Stage::Llm, Some(label)))),
        }
    }

    /// Text arrived; only the first call counts.
    pub fn first_token(&self) {
        if self.first.set(Instant::now()).is_ok()
            && let Some(span) = self.lock().as_mut()
        {
            span.mark();
        }
    }

    /// Records the outcome. A call dropped before it, such as a cancelled
    /// turn, only leaves the in-flight count.
    pub fn finish(&self, result: &Result<Completion, ProviderError>) {
        let total = self.started.elapsed();
        let (provider, model) = (self.provider.clone(), self.model.clone());
        let labels = [("provider", provider), ("model", model)];
        match result {
            Ok(completion) => {
                let first = self.first.get().copied().unwrap_or_else(Instant::now);
                let to_first = first.saturating_duration_since(self.started);
                metrics::histogram!("llm.first_token_ms", &labels)
                    .record(to_first.as_secs_f64() * 1000.0);
                metrics::histogram!("llm.total_ms", &labels).record(total.as_secs_f64() * 1000.0);
                metrics::counter!("llm.requests", &labels).increment(1);
                if let Some(usage) = completion.usage {
                    let input = with(&labels, "direction", "input");
                    let output = with(&labels, "direction", "output");
                    metrics::counter!("llm.tokens", input).increment(usage.input_tokens.into());
                    metrics::counter!("llm.tokens", output).increment(usage.output_tokens.into());
                    let writing = total.saturating_sub(to_first).as_secs_f64();
                    if usage.output_tokens > 1 && writing > 0.05 {
                        metrics::histogram!("llm.tokens_per_s", &labels)
                            .record(f64::from(usage.output_tokens) / writing);
                    }
                }
            }
            Err(error) => {
                metrics::counter!("llm.errors", with(&labels, "kind", error.kind())).increment(1);
            }
        }
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, Option<SpanGuard>> {
        self.span.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl Drop for CallMeter {
    fn drop(&mut self) {
        metrics::gauge!("llm.in_flight").decrement(1.0);
    }
}

/// The chain moved past `provider` after `error`.
pub(crate) fn fallback(provider: &dyn Provider, error: &ProviderError) {
    let model = model_of(provider);
    metrics::counter!(
        "llm.fallbacks",
        "provider" => provider.name().to_owned(),
        "model" => model.clone(),
        "kind" => error.kind()
    )
    .increment(1);
    emit(Activity::Fallback {
        provider: provider.name().to_owned(),
        model,
        kind: error.kind().to_owned(),
    });
}

fn model_of(provider: &dyn Provider) -> String {
    match provider.model() {
        "" => "default".to_owned(),
        model => model.to_owned(),
    }
}

fn with(
    labels: &[(&'static str, String); 2],
    key: &'static str,
    value: &str,
) -> Vec<metrics::Label> {
    labels
        .iter()
        .map(|(k, v)| metrics::Label::new(*k, v.clone()))
        .chain([metrics::Label::new(key, value.to_owned())])
        .collect()
}
