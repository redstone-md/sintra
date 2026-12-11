//! Browser tools: `browser.open`, `browser.snapshot`, `browser.click`,
//! `browser.drag`, `browser.inspect`, `browser.type`, `browser.press`,
//! `browser.scroll`, `browser.wait`,
//! `browser.tabs`, `browser.close` and, when allowed, `browser.eval`, over
//! the built-in browser. Each conversation acts only on its own tabs.

pub(crate) mod args;
mod guard;
mod kind;

pub use guard::PublicAddressGuard;

use crate::application::registry::ToolRegistry;
use crate::domain::tool::{Risk, Tool, ToolContext, ToolOutput};
use async_trait::async_trait;
use kind::{ALWAYS, Kind};
use serde_json::Value;
use sintra_browser::{Access, BrowserError, BrowserService};
use sintra_llm::ToolSpec;
use sintra_shared::DomainError;
use std::sync::Arc;

/// One browser tool.
struct BrowserTool {
    kind: Kind,
    browser: Arc<BrowserService>,
}

impl BrowserTool {
    async fn run(&self, ctx: &ToolContext, args: &Value) -> Result<String, BrowserError> {
        let owner = args::owner(ctx);
        let tab = args::tab(args);
        let tab = tab.as_ref();
        let browser = &self.browser;
        match self.kind {
            Kind::Open => {
                let new_tab = args
                    .get("new_tab")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
                browser
                    .open(&owner, args::required(args, "url")?, new_tab)
                    .await
            }
            Kind::Snapshot => browser.snapshot(&owner, tab).await,
            Kind::Click => browser.click(&owner, tab, &args::target(args)?).await,
            Kind::Drag => browser.drag(&owner, tab, &args::drag(args)?).await,
            Kind::Inspect => browser.inspect(&owner, tab, &args::inspected(args)?).await,
            Kind::Type => {
                let text = args.get("text").and_then(Value::as_str).unwrap_or_default();
                let submit = args.get("submit").and_then(Value::as_bool).unwrap_or(false);
                let element = args::element(args)?;
                browser
                    .type_text(&owner, tab, element.as_ref(), text, submit)
                    .await
            }
            Kind::Press => {
                browser
                    .press(&owner, tab, args::required(args, "key")?)
                    .await
            }
            Kind::Scroll => {
                let element = args::element(args)?;
                browser
                    .scroll(&owner, tab, element.as_ref(), args::pixels(args))
                    .await
            }
            Kind::Wait => {
                let (what, timeout) = args::wait(args)?;
                browser.wait(&owner, tab, &what, timeout).await
            }
            Kind::Eval => {
                browser
                    .eval(&owner, tab, args::required(args, "expression")?)
                    .await
            }
            Kind::Tabs => {
                let tabs = browser.tabs(Access::Owner(&owner)).await;
                serde_json::to_string(&tabs).map_err(|e| BrowserError::Page(e.to_string()))
            }
            Kind::Close => {
                let id = args::tab(args)
                    .ok_or_else(|| BrowserError::Invalid("tab is required".into()))?;
                browser.close(Access::Owner(&owner), &id).await?;
                Ok(format!("tab {id} closed"))
            }
        }
    }
}

#[async_trait]
impl Tool for BrowserTool {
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
        let content = self.run(ctx, &args).await?;
        // Snapshots, titles and script results come from web pages.
        Ok(ToolOutput {
            content,
            tainted: self.kind != Kind::Close,
        })
    }
}

/// Registers the browser tools over `browser`; `browser.eval` only when
/// `[browser] allow_eval` is on.
pub fn register_browser(registry: &mut ToolRegistry, browser: Arc<BrowserService>) {
    let eval = browser.settings().config.allow_eval.then_some(Kind::Eval);
    for kind in ALWAYS.into_iter().chain(eval) {
        registry.register(Arc::new(BrowserTool {
            kind,
            browser: browser.clone(),
        }));
    }
}
