//! Watch tools: `watch.create`, `watch.list` and `watch.cancel` over a
//! [`Watcher`], and the [`PageReader`] the watches read through.

mod args;
mod extract;
mod kind;
mod reader;

pub use reader::PageReader;

use crate::application::registry::ToolRegistry;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use args::{plan, watch_json};
use async_trait::async_trait;
use kind::{ALL, Kind};
use serde_json::Value;
use sintra_browser::{BrowserService, TabId};
use sintra_llm::ToolSpec;
use sintra_scheduler::{WatchError, WatchId, Watcher};
use sintra_shared::DomainError;
use std::sync::Arc;

/// One watch tool.
struct WatchTool {
    kind: Kind,
    watcher: Arc<Watcher>,
    browser: Option<Arc<BrowserService>>,
}

impl WatchTool {
    async fn run(&self, ctx: &ToolContext, args: &Value) -> Result<Value, WatchError> {
        let who = &ctx.requester();
        match self.kind {
            Kind::Create => {
                let tab = self.tab(ctx, args).await?;
                let tab = tab.as_ref().map(|(id, url)| (id.as_str(), url.as_str()));
                Ok(watch_json(
                    &self.watcher.create(who, plan(args, tab)?).await?,
                ))
            }
            Kind::List => {
                let watches = self.watcher.list(who).await?;
                Ok(Value::Array(watches.iter().map(watch_json).collect()))
            }
            Kind::Cancel => {
                let id = args
                    .get("id")
                    .and_then(Value::as_i64)
                    .ok_or_else(|| WatchError::Invalid("id is required".into()))?;
                Ok(watch_json(&self.watcher.cancel(who, WatchId(id)).await?))
            }
        }
    }
}

impl WatchTool {
    /// The browser tab `watch.create` names, checked to be the caller's,
    /// with its current address.
    async fn tab(
        &self,
        ctx: &ToolContext,
        args: &Value,
    ) -> Result<Option<(String, String)>, WatchError> {
        let Some(tab) = crate::builtin::common::args::optional_text(args, "tab") else {
            return Ok(None);
        };
        let browser = self
            .browser
            .as_ref()
            .ok_or_else(|| WatchError::Invalid("the built-in browser is off".into()))?;
        let owner = crate::builtin::browser::args::owner(ctx);
        let (id, url) = browser
            .tab_url(&owner, Some(&TabId::parse(tab)))
            .await
            .map_err(|e| WatchError::Invalid(e.to_string()))?;
        Ok(Some((id.to_string(), url)))
    }
}

#[async_trait]
impl Tool for WatchTool {
    fn spec(&self) -> ToolSpec {
        ToolSpec {
            name: self.kind.name().into(),
            description: self.kind.description().into(),
            parameters: self.kind.parameters(),
        }
    }

    fn capability(&self) -> &str {
        self.kind.name()
    }

    fn risk(&self) -> Risk {
        self.kind.risk()
    }

    async fn call(&self, ctx: &ToolContext, args: Value) -> Result<ToolOutput, DomainError> {
        let result = self.run(ctx, &args).await?;
        // The current value comes from a web page.
        Ok(ToolOutput {
            content: result.to_string(),
            tainted: self.kind != Kind::Cancel,
        })
    }
}

/// Registers the watch tools over `watcher`; with `browser`, a watch may
/// follow one of the caller's open tabs.
pub fn register_watch(
    registry: &mut ToolRegistry,
    watcher: Arc<Watcher>,
    browser: Option<Arc<BrowserService>>,
) {
    for kind in ALL {
        registry.register(Arc::new(WatchTool {
            kind,
            watcher: watcher.clone(),
            browser: browser.clone(),
        }));
    }
}
