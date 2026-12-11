//! One Firefox tab, a top-level browsing context, over WebDriver BiDi.

use super::{bidi_error, keys, remote_value};
use crate::domain::error::BrowserError;
use crate::domain::pointer::PointerStep;
use crate::domain::ports::{PageDriver, World};
use crate::domain::settings::VIEWPORT;
use crate::domain::target::Point;
use async_trait::async_trait;
use base64::Engine;
use serde_json::{Value, json};
use thirtyfour::bidi::BiDi;
use thirtyfour::bidi::modules::script::EvaluateResult;

/// The sandbox Sintra's scripts run in: the page's DOM, not its JavaScript.
const SANDBOX: &str = "sintra";
/// JPEG quality of live-view frames: readable text at a small size.
const SCREENSHOT_QUALITY: f64 = 0.7;
/// The title and address, read together.
const TITLE_AND_URL_JS: &str = "[document.title, location.href]";

/// A Firefox tab.
#[derive(Debug, Clone)]
pub struct FirefoxPage {
    bidi: BiDi,
    context: String,
}

impl FirefoxPage {
    /// The tab `context` with Chrome's viewport size, so boards fit the
    /// same on either engine, headless or in a window.
    pub async fn open(bidi: BiDi, context: String) -> Result<Self, BrowserError> {
        let page = Self { bidi, context };
        let (width, height) = VIEWPORT;
        let viewport = json!({ "width": width, "height": height });
        page.send(
            "browsingContext.setViewport",
            json!({ "viewport": viewport }),
        )
        .await?;
        Ok(page)
    }

    /// Sends `method` for this tab; `params` gain the context.
    async fn send(&self, method: &str, mut params: Value) -> Result<Value, BrowserError> {
        params["context"] = json!(self.context);
        self.bidi.send_raw(method, params).await.map_err(bidi_error)
    }

    /// Runs input actions of one source.
    async fn act(&self, source: Value) -> Result<(), BrowserError> {
        self.send("input.performActions", json!({ "actions": [source] }))
            .await
            .map(drop)
    }
}

#[async_trait]
impl PageDriver for FirefoxPage {
    fn id(&self) -> &str {
        &self.context
    }

    async fn navigate(&self, url: &str) -> Result<(), BrowserError> {
        let params = json!({ "url": url, "wait": "complete" });
        self.send("browsingContext.navigate", params)
            .await
            .map(drop)
    }

    async fn evaluate(&self, script: &str, world: World) -> Result<Value, BrowserError> {
        let mut target = json!({ "context": self.context });
        if world == World::Isolated {
            target["sandbox"] = json!(SANDBOX);
        }
        let params = json!({
            "expression": script,
            "target": target,
            "awaitPromise": true,
            "resultOwnership": "none",
        });
        let result = self
            .bidi
            .send_raw("script.evaluate", params)
            .await
            .map_err(bidi_error)?;
        match serde_json::from_value(result).map_err(|e| BrowserError::Page(e.to_string()))? {
            EvaluateResult::Success { result, .. } => Ok(remote_value::to_json(&result)),
            EvaluateResult::Exception {
                exception_details, ..
            } => {
                let text = exception_details.get("text").and_then(Value::as_str);
                Err(BrowserError::Page(text.unwrap_or("exception").to_owned()))
            }
        }
    }

    async fn title_and_url(&self) -> (String, String) {
        let read = self.evaluate(TITLE_AND_URL_JS, World::Isolated).await;
        let pair: Option<(String, String)> = read.ok().and_then(|v| serde_json::from_value(v).ok());
        pair.unwrap_or_default()
    }

    async fn pointer(&self, steps: &[PointerStep]) -> Result<(), BrowserError> {
        let actions: Vec<Value> = steps.iter().map(|step| pointer_action(*step)).collect();
        self.act(json!({
            "type": "pointer",
            "id": "mouse",
            "parameters": { "pointerType": "mouse" },
            "actions": actions,
        }))
        .await
    }

    async fn insert_text(&self, text: &str) -> Result<(), BrowserError> {
        // One key per character: Firefox types any script, Cyrillic
        // included, from the character itself.
        let actions = keys::typing(text);
        if actions.is_empty() {
            return Ok(());
        }
        self.act(json!({ "type": "key", "id": "keyboard", "actions": actions }))
            .await
    }

    async fn press(&self, key: &str) -> Result<(), BrowserError> {
        let value = keys::key_value(key).ok_or_else(|| BrowserError::unknown_key(key))?;
        let actions = keys::press_and_release(&value);
        self.act(json!({ "type": "key", "id": "keyboard", "actions": actions }))
            .await
    }

    async fn wheel(&self, at: Point, dy: f64) -> Result<(), BrowserError> {
        let (x, y) = (at.x.round() as i64, at.y.round() as i64);
        self.act(json!({
            "type": "wheel",
            "id": "wheel",
            "actions": [{
                "type": "scroll", "x": x, "y": y,
                "deltaX": 0, "deltaY": dy.round() as i64, "origin": "viewport",
            }],
        }))
        .await
    }

    async fn screenshot(&self) -> Result<Vec<u8>, BrowserError> {
        let format = json!({ "type": "image/jpeg", "quality": SCREENSHOT_QUALITY });
        let shot = self
            .send(
                "browsingContext.captureScreenshot",
                json!({ "origin": "viewport", "format": format }),
            )
            .await?;
        let data = shot.get("data").and_then(Value::as_str).unwrap_or("");
        base64::engine::general_purpose::STANDARD
            .decode(data)
            .map_err(|e| BrowserError::Page(format!("unreadable screenshot: {e}")))
    }

    async fn close(&self) {
        if let Err(error) = self.send("browsingContext.close", json!({})).await {
            tracing::debug!(%error, "cannot close a tab");
        }
    }
}

/// One pointer step as a WebDriver action.
fn pointer_action(step: PointerStep) -> Value {
    match step {
        // Input actions take whole CSS pixels.
        PointerStep::Move(Point { x, y }) => json!({
            "type": "pointerMove", "x": x.round() as i64, "y": y.round() as i64,
            "origin": "viewport", "duration": 0,
        }),
        PointerStep::Down => json!({ "type": "pointerDown", "button": 0 }),
        PointerStep::Up => json!({ "type": "pointerUp", "button": 0 }),
        PointerStep::Pause(pause) => json!({
            "type": "pause",
            "duration": u64::try_from(pause.as_millis()).unwrap_or(u64::MAX),
        }),
    }
}
