//! One Chrome tab over the DevTools protocol.

use super::page_error;
use crate::domain::error::BrowserError;
use crate::domain::pointer::PointerStep;
use crate::domain::ports::{PageDriver, World};
use crate::domain::target::Point;
use async_trait::async_trait;
use chromiumoxide::Page;
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, DispatchMouseEventParams, DispatchMouseEventType,
    InsertTextParams, MouseButton,
};
use chromiumoxide::cdp::browser_protocol::page::CaptureScreenshotFormat;
use chromiumoxide::cdp::js_protocol::runtime::{EvaluateParams, ExecutionContextId};
use chromiumoxide::keys::get_key_definition;
use chromiumoxide::page::ScreenshotParams;
use std::time::Duration;
use tokio::task::AbortHandle;

/// How long to wait for the isolated world after a navigation.
const WORLD_WAIT: Duration = Duration::from_secs(2);
/// JPEG quality of live-view frames: readable text at a small size.
const SCREENSHOT_QUALITY: i64 = 70;

/// A Chrome tab and the task guarding its navigations.
#[derive(Debug)]
pub struct ChromePage {
    page: Page,
    id: String,
    guard: AbortHandle,
}

impl ChromePage {
    /// A tab guarded by `guard`.
    pub fn new(page: Page, guard: AbortHandle) -> Self {
        let id = page.target_id().as_ref().to_owned();
        Self { page, id, guard }
    }

    /// The isolated world's context; the main world when it does not come
    /// up, as on a page that is still loading.
    async fn isolated_context(&self) -> Option<ExecutionContextId> {
        let deadline = tokio::time::Instant::now() + WORLD_WAIT;
        loop {
            if let Ok(Some(id)) = self.page.secondary_execution_context().await {
                return Some(id);
            }
            if tokio::time::Instant::now() >= deadline {
                return None;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
    }
}

#[async_trait]
impl PageDriver for ChromePage {
    fn id(&self) -> &str {
        &self.id
    }

    async fn navigate(&self, url: &str) -> Result<(), BrowserError> {
        self.page.goto(url).await.map(drop).map_err(page_error)
    }

    async fn evaluate(
        &self,
        script: &str,
        world: World,
    ) -> Result<serde_json::Value, BrowserError> {
        let mut params = EvaluateParams::new(script);
        if world == World::Isolated {
            params.context_id = self.isolated_context().await;
        }
        params.return_by_value = Some(true);
        params.await_promise = Some(true);
        let result = self
            .page
            .evaluate_expression(params)
            .await
            .map_err(page_error)?;
        // `null` and `undefined` come back without a value.
        Ok(result.value().cloned().unwrap_or(serde_json::Value::Null))
    }

    async fn title_and_url(&self) -> (String, String) {
        let title = self
            .page
            .get_title()
            .await
            .ok()
            .flatten()
            .unwrap_or_default();
        let url = self.page.url().await.ok().flatten().unwrap_or_default();
        (title, url)
    }

    async fn pointer(&self, steps: &[PointerStep]) -> Result<(), BrowserError> {
        let mut at = Point { x: 0.0, y: 0.0 };
        let mut pressed = false;
        for step in steps {
            let (kind, down) = match *step {
                PointerStep::Pause(pause) => {
                    tokio::time::sleep(pause).await;
                    continue;
                }
                PointerStep::Move(point) => {
                    at = point;
                    (DispatchMouseEventType::MouseMoved, pressed)
                }
                PointerStep::Down => (DispatchMouseEventType::MousePressed, true),
                PointerStep::Up => (DispatchMouseEventType::MouseReleased, false),
            };
            let mut event = DispatchMouseEventParams::new(kind.clone(), at.x, at.y);
            // `buttons` is the state after the event; a move while pressed
            // carries the left button, so pages see a drag.
            event.buttons = Some(i64::from(down));
            if kind == DispatchMouseEventType::MouseMoved {
                event.button = Some(if pressed {
                    MouseButton::Left
                } else {
                    MouseButton::None
                });
            } else {
                event.button = Some(MouseButton::Left);
                event.click_count = Some(1);
            }
            pressed = down;
            self.page.execute(event).await.map_err(page_error)?;
        }
        Ok(())
    }

    async fn insert_text(&self, text: &str) -> Result<(), BrowserError> {
        // insertText types any script, Cyrillic included, which per-key
        // events of a US layout cannot.
        self.page
            .execute(InsertTextParams::new(text))
            .await
            .map(drop)
            .map_err(page_error)
    }

    async fn press(&self, key: &str) -> Result<(), BrowserError> {
        let definition = get_key_definition(key).ok_or_else(|| BrowserError::unknown_key(key))?;
        let text = definition
            .text
            .or((definition.key.chars().count() == 1).then_some(definition.key));
        let mut down = DispatchKeyEventParams::new(if text.is_some() {
            DispatchKeyEventType::KeyDown
        } else {
            DispatchKeyEventType::RawKeyDown
        });
        down.key = Some(definition.key.into());
        down.code = Some(definition.code.into());
        down.windows_virtual_key_code = Some(definition.key_code);
        down.native_virtual_key_code = Some(definition.key_code);
        down.text = text.map(Into::into);
        let mut up = down.clone();
        up.r#type = DispatchKeyEventType::KeyUp;
        up.text = None;
        self.page.execute(down).await.map_err(page_error)?;
        self.page.execute(up).await.map_err(page_error)?;
        Ok(())
    }

    async fn wheel(&self, at: Point, dy: f64) -> Result<(), BrowserError> {
        let mut wheel =
            DispatchMouseEventParams::new(DispatchMouseEventType::MouseWheel, at.x, at.y);
        wheel.delta_x = Some(0.0);
        wheel.delta_y = Some(dy);
        self.page.execute(wheel).await.map(drop).map_err(page_error)
    }

    async fn screenshot(&self) -> Result<Vec<u8>, BrowserError> {
        let params = ScreenshotParams::builder()
            .format(CaptureScreenshotFormat::Jpeg)
            .quality(SCREENSHOT_QUALITY)
            .build();
        self.page.screenshot(params).await.map_err(page_error)
    }

    async fn close(&self) {
        self.guard.abort();
        if let Err(error) = self.page.clone().close().await {
            tracing::debug!(%error, "cannot close a tab");
        }
    }
}
