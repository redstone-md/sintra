//! Clicks, typing, keys and scrolling, sent as real input events so pages
//! and games react as they do to a person.

use super::{TabDriver, js_literal, page_error};
use crate::domain::error::BrowserError;
use crate::domain::target::{Click, Element, LiveInput, Point};
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, DispatchMouseEventParams, DispatchMouseEventType,
    InsertTextParams,
};
use chromiumoxide::keys::get_key_definition;
use chromiumoxide::layout::Point as CdpPoint;
use serde::Deserialize;
use std::time::Duration;

/// The locate script.
const LOCATE_JS: &str = include_str!("../js/locate.js");
/// Selects the focused field's content, so typing replaces it.
const SELECT_FOCUSED_JS: &str = "(() => { const el = document.activeElement; \
    if (el && typeof el.select === 'function') el.select(); \
    else if (el && el.isContentEditable) document.execCommand('selectAll'); return null; })()";
/// Time for a page to react to input before it is read again.
const SETTLE: Duration = Duration::from_millis(300);

/// An element's box in viewport pixels.
#[derive(Debug, Deserialize)]
struct Bounds {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl TabDriver {
    /// Clicks an element or a point.
    pub async fn click(&self, click: &Click) -> Result<(), BrowserError> {
        let point = match click {
            Click::At(point) => *point,
            Click::On { element, offset } => {
                let b = self.locate(element).await?;
                match offset {
                    Some(o) => Point {
                        x: b.x + o.x.min(b.width),
                        y: b.y + o.y.min(b.height),
                    },
                    None => Point {
                        x: b.x + b.width / 2.0,
                        y: b.y + b.height / 2.0,
                    },
                }
            }
        };
        self.click_at(point).await
    }

    /// Types `text` into `element`, or into the focused field, replacing
    /// what it held, then presses Enter when `submit` is set.
    pub async fn type_text(
        &self,
        element: Option<&Element>,
        text: &str,
        submit: bool,
    ) -> Result<(), BrowserError> {
        if let Some(element) = element {
            self.click(&Click::On {
                element: element.clone(),
                offset: None,
            })
            .await?;
            let _: serde_json::Value = self.isolated(SELECT_FOCUSED_JS).await?;
        }
        self.insert_text(text).await?;
        if submit {
            self.press("Enter").await?;
        }
        Ok(())
    }

    /// Presses one key by its `KeyboardEvent.key` name, such as `Enter`,
    /// `ArrowUp` or `a`.
    pub async fn press(&self, key: &str) -> Result<(), BrowserError> {
        let definition = get_key_definition(key).ok_or_else(|| {
            BrowserError::Invalid(format!(
                "unknown key {key:?}; use names like Enter, Tab, Escape, ArrowUp, Backspace or a single character"
            ))
        })?;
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
        self.settle().await;
        Ok(())
    }

    /// Scrolls `element` into view, or the page by `dy` pixels.
    pub async fn scroll(&self, element: Option<&Element>, dy: f64) -> Result<(), BrowserError> {
        match element {
            Some(element) => self.locate(element).await.map(drop)?,
            None => {
                let (width, height) = self.viewport().await?;
                self.wheel(width / 2.0, height / 2.0, dy).await?;
            }
        }
        self.settle().await;
        Ok(())
    }

    /// Input forwarded from the dashboard's live view.
    pub async fn live(&self, input: &LiveInput) -> Result<(), BrowserError> {
        match input {
            LiveInput::Click { x, y } => {
                let (width, height) = self.viewport().await?;
                let point = Point {
                    x: x.clamp(0.0, 1.0) * width,
                    y: y.clamp(0.0, 1.0) * height,
                };
                self.click_at(point).await
            }
            LiveInput::Type(text) => self.insert_text(text).await,
            LiveInput::Key(key) => self.press(key).await,
            LiveInput::Scroll(dy) => self.scroll(None, *dy).await,
        }
    }

    async fn click_at(&self, point: Point) -> Result<(), BrowserError> {
        let point = CdpPoint {
            x: point.x,
            y: point.y,
        };
        self.page.click(point).await.map_err(page_error)?;
        self.settle().await;
        Ok(())
    }

    async fn insert_text(&self, text: &str) -> Result<(), BrowserError> {
        // insertText types any script, Cyrillic included, which per-key
        // events of a US layout cannot.
        self.page
            .execute(InsertTextParams::new(text))
            .await
            .map_err(page_error)?;
        self.settle().await;
        Ok(())
    }

    async fn wheel(&self, x: f64, y: f64, dy: f64) -> Result<(), BrowserError> {
        let mut wheel = DispatchMouseEventParams::new(DispatchMouseEventType::MouseWheel, x, y);
        wheel.delta_x = Some(0.0);
        wheel.delta_y = Some(dy);
        self.page.execute(wheel).await.map_err(page_error)?;
        Ok(())
    }

    async fn locate(&self, element: &Element) -> Result<Bounds, BrowserError> {
        let (by_ref, by_selector) = match element {
            Element::Ref(n) => (n.to_string(), "null".to_owned()),
            Element::Selector(selector) => ("null".to_owned(), js_literal(selector)),
        };
        let script = LOCATE_JS
            .replace("__REF__", &by_ref)
            .replace("__SELECTOR__", &by_selector);
        let found: Option<String> =
            self.isolated(&script)
                .await
                .map_err(|error| match element {
                    Element::Selector(s) => {
                        BrowserError::Invalid(format!("{s:?} is not a valid CSS selector"))
                    }
                    Element::Ref(_) => error,
                })?;
        let json = found.ok_or_else(|| BrowserError::NoElement(element.describe()))?;
        serde_json::from_str(&json).map_err(|e| BrowserError::Page(e.to_string()))
    }

    /// The viewport size in CSS pixels.
    async fn viewport(&self) -> Result<(f64, f64), BrowserError> {
        let metrics = self.page.layout_metrics().await.map_err(page_error)?;
        let view = metrics.css_layout_viewport;
        Ok((view.client_width as f64, view.client_height as f64))
    }

    async fn settle(&self) {
        tokio::time::sleep(SETTLE).await;
    }
}
