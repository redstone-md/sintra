//! Falls through providers in order. Free tiers rate-limit often, so a chain of
//! several free providers behaves like one reliable endpoint.

use crate::application::cooldown::Cooldowns;
use crate::application::leaks::repair;
use crate::application::meter::{CallMeter, fallback};
use crate::domain::error::ProviderError;
use crate::domain::leaked::guard::MarkupGuard;
use crate::domain::provider::{Completion, CompletionRequest, OnDelta, Provider};
use backon::{ExponentialBuilder, Retryable};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Ordered providers; the first that answers wins.
///
/// A provider whose model failed recently is skipped while it cools down,
/// unless every provider is cooling. An outage gets a short jittered retry on
/// the same provider before the chain moves on.
pub struct ProviderChain {
    providers: Vec<Arc<dyn Provider>>,
    cooldowns: Arc<Cooldowns>,
    retry: ExponentialBuilder,
}

impl ProviderChain {
    /// Creates a chain with its own cooldowns. The order is the preference
    /// order from the config.
    pub fn new(providers: Vec<Arc<dyn Provider>>) -> Self {
        Self::with_cooldowns(providers, Arc::new(Cooldowns::new()))
    }

    /// Creates a chain over shared cooldowns, which outlive the chain.
    pub fn with_cooldowns(providers: Vec<Arc<dyn Provider>>, cooldowns: Arc<Cooldowns>) -> Self {
        Self {
            providers,
            cooldowns,
            // Two retries, 0.5 s then about 1 s, jittered so restarts of many
            // clients do not hit a recovering server together.
            retry: ExponentialBuilder::default()
                .with_min_delay(Duration::from_millis(500))
                .with_max_delay(Duration::from_secs(4))
                .with_max_times(2)
                .with_jitter(),
        }
    }

    /// The providers in preference order.
    pub fn providers(&self) -> &[Arc<dyn Provider>] {
        &self.providers
    }

    /// The same chain with the provider called `name` (ASCII case ignored)
    /// moved to the front, over the same cooldowns; `None` when no provider
    /// has that name. Lets one conversation prefer another configured model.
    pub fn preferring(&self, name: &str) -> Option<Self> {
        let at = self
            .providers
            .iter()
            .position(|p| p.name().eq_ignore_ascii_case(name))?;
        let mut providers = self.providers.clone();
        let chosen = providers.remove(at);
        providers.insert(0, chosen);
        Some(Self {
            providers,
            cooldowns: self.cooldowns.clone(),
            retry: self.retry,
        })
    }

    /// The cooldown map, to clear it after a key changes.
    pub fn cooldowns(&self) -> &Arc<Cooldowns> {
        &self.cooldowns
    }

    /// Asks each provider in turn until one answers. Stops early on an error that
    /// another provider would repeat.
    pub async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        self.run(request, None).await
    }

    /// Like [`complete`](Self::complete), passing text to `on_delta` as it is
    /// generated. Once a provider has sent text, its failure ends the call:
    /// another provider would repeat text the caller already showed.
    pub async fn stream(
        &self,
        request: &CompletionRequest,
        on_delta: &OnDelta<'_>,
    ) -> Result<Completion, ProviderError> {
        self.run(request, Some(on_delta)).await
    }

    async fn run(
        &self,
        request: &CompletionRequest,
        on_delta: Option<&OnDelta<'_>>,
    ) -> Result<Completion, ProviderError> {
        let ready: Vec<&Arc<dyn Provider>> = self
            .providers
            .iter()
            .filter(|p| self.cooldowns.remaining(&key(p.as_ref())).is_none())
            .collect();
        let candidates = if ready.is_empty() {
            self.providers.iter().collect()
        } else {
            ready
        };
        let mut last = ProviderError::Unavailable("no providers configured".into());
        let mut overflow = None;
        for provider in candidates {
            let provider = provider.as_ref();
            let emitted = AtomicBool::new(false);
            let result = (|| attempt(provider, request, on_delta, &emitted))
                .retry(self.retry)
                .when(|e| {
                    matches!(e, ProviderError::Unavailable(_)) && !emitted.load(Ordering::Relaxed)
                })
                .notify(|error, wait| {
                    tracing::debug!(provider = provider.name(), %error, ?wait, "retrying");
                })
                .await;
            let key = key(provider);
            let error = match result {
                Ok(completion) => {
                    self.cooldowns.succeed(&key);
                    return Ok(repair(completion));
                }
                Err(error) => error,
            };
            let cooldown = self.cooldowns.fail(&key, &error);
            if emitted.load(Ordering::Relaxed) || !error.is_retryable() {
                return Err(error);
            }
            fallback(provider, &error);
            tracing::warn!(
                provider = provider.name(),
                kind = error.kind(),
                ?cooldown,
                "provider failed, trying next"
            );
            if matches!(error, ProviderError::ContextOverflow(_)) {
                overflow = Some(error);
            } else {
                last = error;
            }
        }
        // An overflow tells the caller to shorten the conversation, which may
        // let the providers that failed for other reasons succeed later.
        Err(overflow.unwrap_or(last))
    }
}

fn key(provider: &dyn Provider) -> String {
    Cooldowns::key(provider.name(), provider.model())
}

async fn attempt(
    provider: &dyn Provider,
    request: &CompletionRequest,
    on_delta: Option<&OnDelta<'_>>,
    emitted: &AtomicBool,
) -> Result<Completion, ProviderError> {
    let meter = CallMeter::start(provider);
    let result = deliver(provider, request, on_delta, emitted, &meter).await;
    meter.finish(&result);
    result
}

async fn deliver(
    provider: &dyn Provider,
    request: &CompletionRequest,
    on_delta: Option<&OnDelta<'_>>,
    emitted: &AtomicBool,
    meter: &CallMeter,
) -> Result<Completion, ProviderError> {
    let Some(sink) = on_delta else {
        return provider.complete(request).await;
    };
    // Markup held back by the guard is not "emitted": a provider that fails
    // after it can still be replaced without repeating visible text.
    let guard = Mutex::new(MarkupGuard::default());
    let pass = |text: String| {
        if !text.is_empty() {
            meter.first_token();
            emitted.store(true, Ordering::Relaxed);
            sink(&text);
        }
    };
    let forward = |text: &str| pass(lock(&guard).push(text));
    let completion = provider.stream(request, &forward).await?;
    pass(
        guard
            .into_inner()
            .unwrap_or_else(|e| e.into_inner())
            .finish(),
    );
    Ok(completion)
}

fn lock(guard: &Mutex<MarkupGuard>) -> std::sync::MutexGuard<'_, MarkupGuard> {
    guard.lock().unwrap_or_else(|e| e.into_inner())
}
