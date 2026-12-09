//! Falls through providers in order. Free tiers rate-limit often, so a chain of
//! several free providers behaves like one reliable endpoint.

use crate::domain::provider::{Completion, CompletionRequest, Provider, ProviderError};
use std::sync::Arc;

/// Ordered providers; the first that answers wins.
pub struct ProviderChain {
    providers: Vec<Arc<dyn Provider>>,
}

impl ProviderChain {
    /// Creates a chain. The order is the preference order from the config.
    pub fn new(providers: Vec<Arc<dyn Provider>>) -> Self {
        Self { providers }
    }

    /// Asks each provider in turn until one answers. Stops early on an error that
    /// another provider would repeat.
    pub async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        let mut last = ProviderError::Unavailable("no providers configured".into());
        for provider in &self.providers {
            match provider.complete(request).await {
                Ok(completion) => return Ok(completion),
                Err(error) if error.is_retryable() => {
                    tracing::warn!(
                        provider = provider.name(),
                        ?error,
                        "provider failed, trying next"
                    );
                    last = error;
                }
                Err(error) => return Err(error),
            }
        }
        Err(last)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use async_trait::async_trait;

    struct Fixed(&'static str, Result<(), ProviderError>);

    #[async_trait]
    impl Provider for Fixed {
        fn name(&self) -> &str {
            self.0
        }
        async fn complete(&self, _: &CompletionRequest) -> Result<Completion, ProviderError> {
            self.1.clone().map(|()| Completion {
                provider: self.0.into(),
                ..Completion::default()
            })
        }
    }

    fn chain(steps: Vec<Fixed>) -> ProviderChain {
        ProviderChain::new(
            steps
                .into_iter()
                .map(|p| Arc::new(p) as Arc<dyn Provider>)
                .collect(),
        )
    }

    #[tokio::test]
    async fn rate_limited_provider_falls_through_to_the_next() {
        let c = chain(vec![
            Fixed("nim", Err(ProviderError::RateLimited)),
            Fixed("groq", Ok(())),
        ]);
        let answer = c.complete(&CompletionRequest::default()).await.unwrap();
        assert_eq!(answer.provider, "groq");
    }

    #[tokio::test]
    async fn a_misconfigured_provider_falls_through_to_the_next() {
        let c = chain(vec![
            Fixed("nim", Err(ProviderError::Misconfigured("401".into()))),
            Fixed("groq", Ok(())),
        ]);
        let answer = c.complete(&CompletionRequest::default()).await.unwrap();
        assert_eq!(answer.provider, "groq");
    }

    #[tokio::test]
    async fn a_rejected_request_is_not_retried_elsewhere() {
        let rejected = Err(ProviderError::Rejected("bad schema".into()));
        let c = chain(vec![Fixed("nim", rejected.clone()), Fixed("groq", Ok(()))]);
        assert_eq!(
            c.complete(&CompletionRequest::default()).await,
            Err(ProviderError::Rejected("bad schema".into()))
        );
    }
}
