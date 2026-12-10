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
use sintra_llm::ToolSpec;
use sintra_scheduler::{Requester, WatchError, WatchId, Watcher};
use sintra_shared::DomainError;
use std::sync::Arc;

/// One watch tool.
struct WatchTool {
    kind: Kind,
    watcher: Arc<Watcher>,
}

impl WatchTool {
    async fn run(&self, who: &Requester, args: &Value) -> Result<Value, WatchError> {
        match self.kind {
            Kind::Create => Ok(watch_json(&self.watcher.create(who, plan(args)?).await?)),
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
        let result = self.run(&ctx.requester(), &args).await?;
        // The current value comes from a web page.
        Ok(ToolOutput {
            content: result.to_string(),
            tainted: self.kind != Kind::Cancel,
        })
    }
}

/// Registers the watch tools over `watcher`.
pub fn register_watch(registry: &mut ToolRegistry, watcher: Arc<Watcher>) {
    for kind in ALL {
        registry.register(Arc::new(WatchTool {
            kind,
            watcher: watcher.clone(),
        }));
    }
}
