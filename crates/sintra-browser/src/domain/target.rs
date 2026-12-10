//! Where an action lands and what a wait waits for.

use crate::domain::error::BrowserError;
use std::time::Duration;

/// Longest CSS selector or wait text.
const MAX_QUERY_CHARS: usize = 500;
/// Longest wait.
pub const MAX_WAIT: Duration = Duration::from_secs(30);

/// An element: a numbered ref from the last snapshot or a CSS selector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Element {
    /// `[n]` in the snapshot.
    Ref(u32),
    /// A CSS selector; the first match is used.
    Selector(String),
}

impl Element {
    /// The element from a ref or a selector; at most one of them.
    pub fn from_parts(
        r#ref: Option<u32>,
        selector: Option<&str>,
    ) -> Result<Option<Self>, BrowserError> {
        match (r#ref, selector.map(str::trim).filter(|s| !s.is_empty())) {
            (None, None) => Ok(None),
            (Some(n), None) => Ok(Some(Self::Ref(n))),
            (None, Some(selector)) => Ok(Some(Self::Selector(query(selector, "selector")?))),
            (Some(_), Some(_)) => Err(BrowserError::Invalid(
                "give ref or selector, not both".into(),
            )),
        }
    }

    /// How errors name it.
    pub fn describe(&self) -> String {
        match self {
            Self::Ref(n) => format!("ref {n}"),
            Self::Selector(selector) => format!("selector {selector:?}"),
        }
    }
}

/// A point in CSS pixels: in the viewport, or inside an element.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// From the left.
    pub x: f64,
    /// From the top.
    pub y: f64,
}

/// Where a click lands.
#[derive(Debug, Clone, PartialEq)]
pub enum Click {
    /// The centre of an element, or `offset` from its top-left corner, as on
    /// a canvas board.
    On {
        /// The element.
        element: Element,
        /// A point inside it.
        offset: Option<Point>,
    },
    /// A point of the viewport.
    At(Point),
}

impl Click {
    /// The click from optional parts: an element, a point, or both.
    pub fn from_parts(
        element: Option<Element>,
        point: Option<Point>,
    ) -> Result<Self, BrowserError> {
        if let Some(p) = point
            && !(p.x.is_finite() && p.y.is_finite() && p.x >= 0.0 && p.y >= 0.0)
        {
            return Err(BrowserError::Invalid(
                "x and y must be non-negative numbers".into(),
            ));
        }
        match (element, point) {
            (Some(element), offset) => Ok(Self::On { element, offset }),
            (None, Some(point)) => Ok(Self::At(point)),
            (None, None) => Err(BrowserError::Invalid(
                "give ref, selector or x and y".into(),
            )),
        }
    }
}

/// What `browser.wait` waits for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WaitFor {
    /// Text that appears anywhere on the page.
    Text(String),
    /// An element matching a CSS selector.
    Selector(String),
    /// A fixed pause.
    Delay(Duration),
}

impl WaitFor {
    /// The wait from exactly one of its parts.
    pub fn from_parts(
        text: Option<&str>,
        selector: Option<&str>,
        ms: Option<u64>,
    ) -> Result<Self, BrowserError> {
        let text = text.filter(|t| !t.trim().is_empty());
        let selector = selector.map(str::trim).filter(|s| !s.is_empty());
        match (text, selector, ms) {
            (Some(text), None, None) => Ok(Self::Text(query(text, "text")?)),
            (None, Some(selector), None) => Ok(Self::Selector(query(selector, "selector")?)),
            (None, None, Some(ms)) => Ok(Self::Delay(Duration::from_millis(ms).min(MAX_WAIT))),
            _ => Err(BrowserError::Invalid(
                "give exactly one of text, selector and ms".into(),
            )),
        }
    }
}

fn query(text: &str, name: &str) -> Result<String, BrowserError> {
    if text.chars().count() > MAX_QUERY_CHARS {
        return Err(BrowserError::Invalid(format!(
            "{name} must have at most {MAX_QUERY_CHARS} characters"
        )));
    }
    Ok(text.to_owned())
}

/// Input the dashboard forwards to a tab while the owner solves a check or
/// signs in. Coordinates are fractions of the viewport, so the dashboard
/// need not know its size.
#[derive(Debug, Clone, PartialEq)]
pub enum LiveInput {
    /// A click at a fraction of the width and height.
    Click {
        /// 0 at the left, 1 at the right.
        x: f64,
        /// 0 at the top, 1 at the bottom.
        y: f64,
    },
    /// Text typed into the focused field.
    Type(String),
    /// One key, such as `Enter` or `Tab`.
    Key(String),
    /// A wheel scroll by this many CSS pixels; negative scrolls up.
    Scroll(f64),
}
