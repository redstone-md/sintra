//! `http.request`: one call to a public HTTP API, such as making a move in
//! an online game. It sends data out, so its capability is not covered by
//! `web.*` and `acl.toml` grants it to the owner only unless a rule names it.

use super::fetcher::{Fetcher, Request};
use crate::builtin::common::args;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use reqwest::Method;
use serde_json::{Value, json};
use sintra_config::ConfigStore;
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

/// The capability and name of the tool.
const NAME: &str = "http.request";
/// Methods the tool sends.
const METHODS: [&str; 5] = ["GET", "POST", "PUT", "PATCH", "DELETE"];

/// The `http.request` tool.
pub(crate) struct HttpRequest {
    fetcher: Fetcher,
    config: Arc<ConfigStore>,
}

impl HttpRequest {
    /// Creates the tool over the live configuration.
    pub(crate) fn new(config: Arc<ConfigStore>) -> Result<Self, DomainError> {
        Ok(Self {
            fetcher: Fetcher::new()?,
            config,
        })
    }
}

/// The request the arguments describe; a `json` body sets its content type
/// unless a header does.
fn request(args: &Value) -> Result<Request, DomainError> {
    let method = args::optional_text(args, "method")
        .unwrap_or("GET")
        .to_ascii_uppercase();
    if !METHODS.contains(&method.as_str()) {
        return Err(DomainError::invalid(format!(
            "method must be one of {}",
            METHODS.join(", ")
        )));
    }
    let url = Url::parse(args::text(args, "url")?)
        .map_err(|_| DomainError::invalid("this is not a valid link"))?;
    let mut headers: Vec<(String, String)> = args
        .get("headers")
        .and_then(Value::as_object)
        .into_iter()
        .flatten()
        .filter_map(|(name, value)| Some((name.clone(), value.as_str()?.to_owned())))
        .collect();
    let body = match (args.get("json"), args::optional_text(args, "body")) {
        (Some(_), Some(_)) => return Err(DomainError::invalid("give either json or body")),
        (Some(json), None) => {
            if !headers
                .iter()
                .any(|(n, _)| n.eq_ignore_ascii_case("content-type"))
            {
                headers.push(("content-type".into(), "application/json".into()));
            }
            Some(json.to_string())
        }
        (None, body) => body.map(str::to_owned),
    };
    Ok(Request {
        method: Method::from_bytes(method.as_bytes())
            .map_err(|_| DomainError::invalid("bad method"))?,
        url,
        headers,
        body,
    })
}

#[async_trait]
impl Tool for HttpRequest {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: NAME.into(),
            description: "Call a public HTTP API: GET, POST, PUT, PATCH or DELETE with optional \
                          headers and a JSON or text body, e.g. to join an online game room or \
                          make a move through the site's API. Returns the status and the text \
                          answer. Local and private network addresses are refused."
                .into(),
            parameters: json!({
                "type": "object",
                "properties": {
                    "method": {"type": "string", "enum": METHODS, "description": "Default GET"},
                    "url": {"type": "string", "description": "The full http(s) address"},
                    "headers": {"type": "object", "additionalProperties": {"type": "string"}},
                    "json": {"description": "A JSON body; sets Content-Type: application/json"},
                    "body": {"type": "string", "description": "A text body instead of json"}
                },
                "required": ["url"],
                "additionalProperties": false
            }),
        }
    }

    fn capability(&self) -> &str {
        NAME
    }

    fn risk(&self) -> Risk {
        Risk::Exfil
    }

    async fn call(&self, _ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let web = self.config.get().tools.web.clone();
        let timeout = Duration::from_secs(web.timeout_secs);
        let page = self
            .fetcher
            .send(request(&args)?, web.fetch_max_bytes, timeout)
            .await?;
        let mut content = format!("HTTP {}\n", page.status);
        content.push_str(&args::shorten(page.body.trim(), web.fetch_max_chars));
        if page.cut {
            content.push_str("\n[the answer was longer than the download limit]");
        }
        Ok(ToolOutput {
            content,
            tainted: true,
        })
    }
}
