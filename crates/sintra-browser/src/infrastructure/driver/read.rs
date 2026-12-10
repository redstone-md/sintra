//! Reading a tab: waits, its HTML and text for watches, screenshots for the
//! live view and the model's own JavaScript when `allow_eval` is on.

use super::{TabDriver, js_literal, page_error};
use crate::domain::error::BrowserError;
use crate::domain::target::{MAX_WAIT, WaitFor};
use chromiumoxide::cdp::browser_protocol::page::CaptureScreenshotFormat;
use chromiumoxide::page::ScreenshotParams;
use std::time::Duration;

/// Time between checks of a wait.
const POLL: Duration = Duration::from_millis(250);
/// JPEG quality of live-view frames: readable text at a small size.
const SCREENSHOT_QUALITY: i64 = 70;
/// Longest result of `browser.eval`.
const MAX_EVAL_CHARS: usize = 4_000;
/// The page's visible text.
const TEXT_JS: &str = "document.body ? document.body.innerText : ''";

impl TabDriver {
    /// Waits for text, an element or a fixed time, at most `timeout`.
    pub async fn wait(&self, what: &WaitFor, timeout: Duration) -> Result<(), BrowserError> {
        let check = match what {
            WaitFor::Delay(pause) => {
                tokio::time::sleep(*pause).await;
                return Ok(());
            }
            WaitFor::Text(text) => format!(
                "!!document.body && document.body.innerText.includes({})",
                js_literal(text)
            ),
            WaitFor::Selector(selector) => {
                format!("!!document.querySelector({})", js_literal(selector))
            }
        };
        let deadline = tokio::time::Instant::now() + timeout.min(MAX_WAIT);
        loop {
            // A navigation in between destroys the context; keep waiting.
            if self.isolated::<bool>(&check).await.unwrap_or(false) {
                return Ok(());
            }
            if tokio::time::Instant::now() >= deadline {
                return Err(BrowserError::Timeout(format!(
                    "waited {} s and it did not appear",
                    timeout.min(MAX_WAIT).as_secs()
                )));
            }
            tokio::time::sleep(POLL).await;
        }
    }

    /// The page's current HTML, as scripts left it.
    pub async fn html(&self) -> Result<String, BrowserError> {
        self.page.content().await.map_err(page_error)
    }

    /// The page's visible text.
    pub async fn visible_text(&self) -> Result<String, BrowserError> {
        self.isolated(TEXT_JS).await
    }

    /// The viewport as a JPEG.
    pub async fn screenshot(&self) -> Result<Vec<u8>, BrowserError> {
        let params = ScreenshotParams::builder()
            .format(CaptureScreenshotFormat::Jpeg)
            .quality(SCREENSHOT_QUALITY)
            .build();
        self.page.screenshot(params).await.map_err(page_error)
    }

    /// Runs `expression` in the page's own world and returns its value as
    /// JSON text, cut to a few thousand characters.
    pub async fn eval(&self, expression: &str) -> Result<String, BrowserError> {
        let result = self
            .page
            .evaluate_expression(expression)
            .await
            .map_err(|e| BrowserError::Invalid(format!("the script failed: {e}")))?;
        let value = result.value().cloned().unwrap_or(serde_json::Value::Null);
        let text = value.to_string();
        Ok(text.chars().take(MAX_EVAL_CHARS).collect())
    }
}
