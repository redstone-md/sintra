//! `web.search`: asks the configured providers in order until one finds
//! something.

use super::search::keys::KeyRing;
use super::search::{Hit, brave, duckduckgo, render, searxng, tavily};
use crate::builtin::common::args;
use crate::builtin::common::http::{Http, HttpFailure};
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use reqwest::header::AUTHORIZATION;
use serde_json::{Value, json};
use sintra_config::{ConfigStore, SearchProvider, SecretStore, WebToolsConfig};
use sintra_llm::ToolSpec;
use sintra_shared::{DomainError, Locale};
use std::sync::Arc;
use std::time::Duration;

/// Longest accepted query.
const MAX_QUERY_CHARS: usize = 400;

/// The `web.search` tool.
pub(crate) struct WebSearch {
    http: Http,
    config: Arc<ConfigStore>,
    secrets: Arc<SecretStore>,
    brave: KeyRing,
    tavily: KeyRing,
}

/// What one provider did with the query.
enum Outcome {
    Found(Vec<Hit>),
    /// Not set up: no URL or no key.
    Skipped,
    Failed(String),
}

impl WebSearch {
    /// Creates the tool over the live configuration and the key store.
    pub(crate) fn new(http: Http, config: Arc<ConfigStore>, secrets: Arc<SecretStore>) -> Self {
        Self {
            http,
            config,
            secrets,
            brave: KeyRing::default(),
            tavily: KeyRing::default(),
        }
    }

    async fn ask(
        &self,
        provider: SearchProvider,
        web: &WebToolsConfig,
        query: &Query<'_>,
    ) -> Outcome {
        let client = self.http.client();
        let (locale, max) = (query.locale, query.max);
        let request = match provider {
            SearchProvider::Searxng => {
                let base = web.searxng_url.as_deref();
                match base.and_then(|base| searxng::url(base, query.text, locale)) {
                    Some(url) => client.get(url),
                    None => return Outcome::Skipped,
                }
            }
            SearchProvider::Duckduckgo => client.get(duckduckgo::url(query.text, locale)),
            SearchProvider::Brave | SearchProvider::Tavily => {
                return self.ask_with_keys(provider, web, query).await;
            }
        };
        let body = self.http.text(request.timeout(query.timeout)).await;
        outcome(provider, body, |body| match provider {
            SearchProvider::Duckduckgo => Ok(duckduckgo::parse(body, max)),
            _ => searxng::parse(body, max),
        })
    }

    /// Brave and Tavily, trying the keys in turn while a key is refused or
    /// rate-limited.
    async fn ask_with_keys(
        &self,
        provider: SearchProvider,
        web: &WebToolsConfig,
        query: &Query<'_>,
    ) -> Outcome {
        let brave = provider == SearchProvider::Brave;
        let ring = if brave { &self.brave } else { &self.tavily };
        let keys = ring.turn(web.keys(provider), |name| self.secrets.get(name));
        if keys.is_empty() {
            return Outcome::Skipped;
        }
        let client = self.http.client();
        let mut body = Err(HttpFailure::Network);
        for key in keys {
            let request = if brave {
                client
                    .get(brave::url(query.text, query.locale, query.max))
                    .header("X-Subscription-Token", key)
            } else {
                client
                    .post(tavily::ENDPOINT)
                    .header(AUTHORIZATION, format!("Bearer {key}"))
                    .json(&tavily::body(query.text, query.max))
            };
            body = self.http.text(request.timeout(query.timeout)).await;
            if !matches!(&body, Err(failure) if failure.is_key_problem()) {
                break;
            }
        }
        let parse = if brave { brave::parse } else { tavily::parse };
        outcome(provider, body, |body| parse(body, query.max))
    }
}

/// One search as the providers get it.
struct Query<'a> {
    text: &'a str,
    locale: Locale,
    max: usize,
    timeout: Duration,
}

fn outcome(
    provider: SearchProvider,
    body: Result<String, HttpFailure>,
    parse: impl FnOnce(&str) -> Result<Vec<Hit>, String>,
) -> Outcome {
    match body {
        Ok(body) => parse(&body).map_or_else(
            |reason| Outcome::Failed(format!("{}: {reason}", provider.id())),
            Outcome::Found,
        ),
        Err(failure) => Outcome::Failed(failure.into_error(provider.id()).message().to_owned()),
    }
}

#[async_trait]
impl Tool for WebSearch {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "web.search".into(),
            description: "Search the web for current facts, news, prices, schedules or anything \
                          you are unsure of. Returns titles, links and short snippets; call \
                          web.fetch on a link to read a page. Write the query as a search engine \
                          query in the user's language."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "The search query" },
                    "max_results": { "type": "integer", "minimum": 1, "maximum": 10 }
                },
                "required": ["query"],
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        "web.search"
    }

    fn risk(&self) -> Risk {
        Risk::Read
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let query = args::shorten(args::text(&args, "query")?, MAX_QUERY_CHARS);
        let web = self.config.get().tools.web.clone();
        let max = args::clamped(&args, "max_results", 1, 10)
            .map_or(web.max_results, |n| n as usize)
            .min(web.max_results);
        let query = Query {
            text: &query,
            locale: ctx.principal.locale,
            max,
            timeout: Duration::from_secs(web.timeout_secs),
        };
        let mut failures = Vec::new();
        for provider in web.search_providers.iter().copied() {
            match self.ask(provider, &web, &query).await {
                Outcome::Found(hits) if !hits.is_empty() => {
                    return Ok(ToolOutput {
                        content: render(&hits, provider.id()),
                        tainted: true,
                    });
                }
                Outcome::Found(_) => failures.push(format!("{}: nothing found", provider.id())),
                Outcome::Skipped => {}
                Outcome::Failed(reason) => {
                    tracing::warn!(provider = provider.id(), %reason, "web search failed");
                    failures.push(reason);
                }
            }
        }
        if failures.is_empty() {
            return Err(DomainError::unavailable("no search provider is set up"));
        }
        Err(DomainError::unavailable(format!(
            "the search found nothing ({})",
            failures.join("; ")
        )))
    }
}
