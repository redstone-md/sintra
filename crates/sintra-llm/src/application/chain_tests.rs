//! The chain's fallback, cooldown, retry and streaming rules.

use crate::application::chain::ProviderChain;
use crate::domain::error::ProviderError;
use crate::domain::provider::{Completion, CompletionRequest, OnDelta, Provider};
use async_trait::async_trait;
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Plays queued outcomes; the last one repeats. `Ok` streams "a" then "b".
/// An error after a delta models a stream that broke mid-answer.
struct Scripted {
    name: &'static str,
    outcomes: Mutex<Vec<Result<(), ProviderError>>>,
    delta_before_error: bool,
    calls: Mutex<usize>,
}

impl Scripted {
    fn new(name: &'static str, outcomes: Vec<Result<(), ProviderError>>) -> Arc<Self> {
        Arc::new(Self {
            name,
            outcomes: Mutex::new(outcomes),
            delta_before_error: false,
            calls: Mutex::new(0),
        })
    }

    fn answer(&self) -> Completion {
        Completion {
            text: "ab".into(),
            provider: self.name.into(),
            ..Completion::default()
        }
    }

    fn calls(&self) -> usize {
        *self.calls.lock().unwrap()
    }

    fn next(&self) -> Result<(), ProviderError> {
        *self.calls.lock().unwrap() += 1;
        let mut outcomes = self.outcomes.lock().unwrap();
        if outcomes.len() > 1 {
            outcomes.remove(0)
        } else {
            outcomes[0].clone()
        }
    }
}

#[async_trait]
impl Provider for Scripted {
    fn name(&self) -> &str {
        self.name
    }

    async fn complete(&self, _: &CompletionRequest) -> Result<Completion, ProviderError> {
        self.next().map(|()| self.answer())
    }

    async fn stream(
        &self,
        _: &CompletionRequest,
        on_delta: &OnDelta<'_>,
    ) -> Result<Completion, ProviderError> {
        let outcome = self.next();
        if outcome.is_ok() || self.delta_before_error {
            on_delta("a");
        }
        outcome?;
        on_delta("b");
        Ok(self.answer())
    }
}

fn chain(providers: &[&Arc<Scripted>]) -> ProviderChain {
    ProviderChain::new(
        providers
            .iter()
            .map(|p| (*p).clone() as Arc<dyn Provider>)
            .collect(),
    )
}

fn request() -> CompletionRequest {
    CompletionRequest::default()
}

#[tokio::test(start_paused = true)]
async fn errors_fall_through_unless_the_request_itself_is_rejected() {
    let nim = Scripted::new("nim", vec![Err(ProviderError::RateLimited)]);
    let gemini = Scripted::new(
        "gemini",
        vec![Err(ProviderError::Misconfigured("401".into()))],
    );
    let groq = Scripted::new("groq", vec![Ok(())]);
    let answer = chain(&[&nim, &gemini, &groq])
        .complete(&request())
        .await
        .unwrap();
    assert_eq!(answer.provider, "groq");

    let rejected = ProviderError::Rejected("bad schema".into());
    let nim = Scripted::new("nim", vec![Err(rejected.clone())]);
    let groq = Scripted::new("groq", vec![Ok(())]);
    assert_eq!(
        chain(&[&nim, &groq]).complete(&request()).await,
        Err(rejected)
    );
}

#[tokio::test(start_paused = true)]
async fn a_rate_limited_provider_cools_down_with_backoff() {
    let nim = Scripted::new(
        "nim",
        vec![
            Err(ProviderError::RateLimited),
            Err(ProviderError::RateLimited),
            Ok(()),
        ],
    );
    let groq = Scripted::new("groq", vec![Ok(())]);
    let chain = chain(&[&nim, &groq]);

    chain.complete(&request()).await.unwrap();
    chain.complete(&request()).await.unwrap();
    assert_eq!(nim.calls(), 1, "skipped while cooling");

    tokio::time::advance(Duration::from_secs(61)).await;
    chain.complete(&request()).await.unwrap();
    assert_eq!(nim.calls(), 2, "tried again after a minute");

    // The second failure in a row cools it for five minutes.
    tokio::time::advance(Duration::from_secs(120)).await;
    chain.complete(&request()).await.unwrap();
    assert_eq!(nim.calls(), 2);
    tokio::time::advance(Duration::from_secs(200)).await;
    assert_eq!(chain.complete(&request()).await.unwrap().provider, "nim");
}

#[tokio::test(start_paused = true)]
async fn when_every_provider_cools_down_they_are_tried_anyway() {
    let nim = Scripted::new("nim", vec![Err(ProviderError::RateLimited), Ok(())]);
    let chain = chain(&[&nim]);
    assert!(chain.complete(&request()).await.is_err());
    assert_eq!(chain.complete(&request()).await.unwrap().provider, "nim");
}

#[tokio::test(start_paused = true)]
async fn an_outage_is_retried_on_the_same_provider_first() {
    let down = ProviderError::Unavailable("502".into());
    let nim = Scripted::new("nim", vec![Err(down.clone()), Err(down), Ok(())]);
    let groq = Scripted::new("groq", vec![Ok(())]);
    let answer = chain(&[&nim, &groq]).complete(&request()).await.unwrap();
    assert_eq!(answer.provider, "nim");
    assert_eq!((nim.calls(), groq.calls()), (3, 0));
}

#[tokio::test(start_paused = true)]
async fn streaming_falls_back_only_before_the_first_delta() {
    let seen = Arc::new(Mutex::new(String::new()));
    let sink = {
        let seen = seen.clone();
        move |text: &str| seen.lock().unwrap().push_str(text)
    };
    let nim = Scripted::new("nim", vec![Err(ProviderError::RateLimited)]);
    let groq = Scripted::new("groq", vec![Ok(())]);
    let answer = chain(&[&nim, &groq])
        .stream(&request(), &sink)
        .await
        .unwrap();
    assert_eq!(
        (answer.provider.as_str(), seen.lock().unwrap().as_str()),
        ("groq", "ab")
    );

    seen.lock().unwrap().clear();
    let broken = Arc::new(Scripted {
        delta_before_error: true,
        ..Arc::into_inner(Scripted::new(
            "nim",
            vec![Err(ProviderError::Unavailable("reset".into()))],
        ))
        .unwrap()
    });
    let groq = Scripted::new("groq", vec![Ok(())]);
    let result = chain(&[&broken, &groq]).stream(&request(), &sink).await;
    assert!(matches!(result, Err(ProviderError::Unavailable(_))));
    assert_eq!(
        (broken.calls(), groq.calls()),
        (1, 0),
        "no retry, no fallback"
    );
    assert_eq!(seen.lock().unwrap().as_str(), "a");
}

#[tokio::test]
async fn a_preferred_provider_answers_first_and_shares_the_cooldowns() {
    let nim = Scripted::new("nim", vec![Ok(())]);
    let groq = Scripted::new("groq", vec![Ok(())]);
    let base = chain(&[&nim, &groq]);
    let preferred = base.preferring("GROQ").expect("a configured provider");
    assert_eq!(
        preferred.complete(&request()).await.unwrap().provider,
        "groq"
    );
    assert!(Arc::ptr_eq(preferred.cooldowns(), base.cooldowns()));
    assert_eq!(preferred.providers().len(), 2);
    assert!(base.preferring("openai").is_none());
}

/// Streams DeepSeek DSML as plain content, the way some servers pass it on.
struct Leaky;

impl Leaky {
    const PARTS: [&'static str; 3] = [
        "Ок.\n\n<｜DSML｜func",
        "tion_calls>\n<｜DSML｜invoke name=\"time__now\">\n<｜DSML｜parameter name=\"tz\" ",
        "string=\"true\">UTC</｜DSML｜parameter>\n</｜DSML｜invoke>\n</｜DSML｜function_calls>",
    ];
}

#[async_trait]
impl Provider for Leaky {
    fn name(&self) -> &str {
        "leaky"
    }

    async fn complete(&self, _: &CompletionRequest) -> Result<Completion, ProviderError> {
        Ok(Completion {
            text: Self::PARTS.concat(),
            ..Completion::default()
        })
    }

    async fn stream(
        &self,
        request: &CompletionRequest,
        on_delta: &OnDelta<'_>,
    ) -> Result<Completion, ProviderError> {
        Self::PARTS.iter().for_each(|part| on_delta(part));
        self.complete(request).await
    }
}

#[tokio::test]
async fn tool_calls_leaked_as_text_run_and_are_never_shown() {
    let seen = Mutex::new(String::new());
    let sink = |text: &str| seen.lock().unwrap().push_str(text);
    let chain = ProviderChain::new(vec![Arc::new(Leaky) as Arc<dyn Provider>]);
    let answer = chain.stream(&request(), &sink).await.unwrap();
    assert_eq!(seen.lock().unwrap().as_str(), "Ок.\n\n");
    assert_eq!(answer.text, "Ок.");
    assert_eq!(answer.tool_calls[0].name, "time.now");
    assert_eq!(
        answer.tool_calls[0].arguments,
        serde_json::json!({"tz": "UTC"})
    );
    assert!(!answer.malformed_tool_markup);
}
