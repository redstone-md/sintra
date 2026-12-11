//! Clicks, drags, typing, keys and scrolling, sent as real input events so
//! pages and games react as they do to a person.

use super::{Page, js_literal};
use crate::domain::error::BrowserError;
use crate::domain::pointer::{Drag, PointerStep};
use crate::domain::target::{Element, LiveInput, Offset, Point, Target};
use serde::Deserialize;
use std::time::Duration;

/// The locate script.
const LOCATE_JS: &str = include_str!("js/locate.js");
/// Selects the focused field's content, so typing replaces it.
const SELECT_FOCUSED_JS: &str = "(() => { const el = document.activeElement; \
    if (el && typeof el.select === 'function') el.select(); \
    else if (el && el.isContentEditable) document.execCommand('selectAll'); return null; })()";
/// The layout viewport in CSS pixels, without scroll bars.
const VIEWPORT_JS: &str = "(() => { const root = document.documentElement; \
    return [root && root.clientWidth || innerWidth, root && root.clientHeight || innerHeight]; })()";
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

impl Page {
    /// Clicks an element or a point.
    pub async fn click(&self, target: &Target) -> Result<(), BrowserError> {
        let point = self.point(target, true).await?;
        self.click_at(point).await
    }

    /// Presses on `drag.from`, moves to `drag.to` in steps and releases
    /// there. Only the start scrolls into view, so both points are read in
    /// the same scroll position.
    pub async fn drag(&self, drag: &Drag) -> Result<(), BrowserError> {
        let from = self.point(&drag.from, true).await?;
        let to = self.point(&drag.to, false).await?;
        self.driver
            .pointer(&PointerStep::drag(from, to, drag.steps))
            .await?;
        self.settle().await;
        Ok(())
    }

    /// The viewport point of `target`, scrolling its element into view
    /// when `scroll` is set.
    async fn point(&self, target: &Target, scroll: bool) -> Result<Point, BrowserError> {
        let (element, offset) = match target {
            Target::At(point) => return Ok(*point),
            Target::On { element, offset } => (element, offset),
        };
        let b = self.locate(element, scroll).await?;
        Ok(match offset {
            Some(Offset::Pixels(o)) => Point {
                x: b.x + o.x.min(b.width),
                y: b.y + o.y.min(b.height),
            },
            Some(Offset::Fraction(f)) => Point {
                x: b.x + f.x * b.width,
                y: b.y + f.y * b.height,
            },
            None => Point {
                x: b.x + b.width / 2.0,
                y: b.y + b.height / 2.0,
            },
        })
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
            self.click(&Target::On {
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
        self.driver.press(key).await?;
        self.settle().await;
        Ok(())
    }

    /// Scrolls `element` into view, or the page by `dy` pixels.
    pub async fn scroll(&self, element: Option<&Element>, dy: f64) -> Result<(), BrowserError> {
        match element {
            Some(element) => self.locate(element, true).await.map(drop)?,
            None => {
                let (width, height) = self.viewport().await?;
                let centre = Point {
                    x: width / 2.0,
                    y: height / 2.0,
                };
                self.driver.wheel(centre, dy).await?;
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
        self.driver.pointer(&PointerStep::click(point)).await?;
        self.settle().await;
        Ok(())
    }

    async fn insert_text(&self, text: &str) -> Result<(), BrowserError> {
        self.driver.insert_text(text).await?;
        self.settle().await;
        Ok(())
    }

    async fn locate(&self, element: &Element, scroll: bool) -> Result<Bounds, BrowserError> {
        let (by_ref, by_selector) = match element {
            Element::Ref(n) => (n.to_string(), "null".to_owned()),
            Element::Selector(selector) => ("null".to_owned(), js_literal(selector)),
        };
        let script = LOCATE_JS
            .replace("__REF__", &by_ref)
            .replace("__SELECTOR__", &by_selector)
            .replace("__SCROLL__", if scroll { "true" } else { "false" });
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
        self.isolated(VIEWPORT_JS).await
    }

    async fn settle(&self) {
        tokio::time::sleep(SETTLE).await;
    }
}
