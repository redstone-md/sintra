//! `web.fetch`: the readable text of one public web page.

use super::extract::{Readable, readable_html, squeeze};
use super::fetcher::{Fetcher, Kind};
use crate::builtin::common::args;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_config::ConfigStore;
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

/// The `web.fetch` tool.
pub(crate) struct WebFetch {
    fetcher: Fetcher,
    config: Arc<ConfigStore>,
}

impl WebFetch {
    /// Creates the tool over the live configuration.
    pub(crate) fn new(config: Arc<ConfigStore>) -> Result<Self, DomainError> {
        Ok(Self {
            fetcher: Fetcher::new()?,
            config,
        })
    }
}

#[async_trait]
impl Tool for WebFetch {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: "web.fetch".into(),
            description: "Read a public web page (http or https) and get its main text, \
                          shortened. Use it on links from web.search or links the user gives. \
                          Local and private network addresses are refused."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "url": { "type": "string", "description": "The full http(s) link" }
                },
                "required": ["url"],
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        "web.fetch"
    }

    // The fetch only reads, though the address itself goes out to the site.
    fn risk(&self) -> Risk {
        Risk::Read
    }

    async fn call(&self, _ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let url = Url::parse(args::text(&args, "url")?)
            .map_err(|_| DomainError::invalid("this is not a valid link"))?;
        let web = self.config.get().tools.web.clone();
        let timeout = Duration::from_secs(web.timeout_secs);
        let page = self
            .fetcher
            .fetch(url, web.fetch_max_bytes, timeout)
            .await?;
        let address = page.url.to_string();
        let readable = match page.kind {
            Kind::Html => {
                let body = page.body;
                let at = address.clone();
                tokio::task::spawn_blocking(move || readable_html(&body, &at))
                    .await
                    .map_err(|_| DomainError::unavailable("the page could not be read"))?
            }
            Kind::Text => Readable {
                title: String::new(),
                text: squeeze(&page.body),
            },
        };
        if readable.text.is_empty() {
            return Err(DomainError::unavailable("the page has no readable text"));
        }
        let mut content = String::new();
        if !readable.title.is_empty() {
            content.push_str(&format!("{}\n", readable.title));
        }
        content.push_str(&format!("<{address}>\n\n"));
        content.push_str(&args::shorten(&readable.text, web.fetch_max_chars));
        if page.cut {
            content.push_str("\n[the page was longer than the download limit]");
        }
        Ok(ToolOutput {
            content,
            tainted: true,
        })
    }
}
