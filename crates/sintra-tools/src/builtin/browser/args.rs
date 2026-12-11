//! Tool arguments read into browser targets.

use crate::builtin::common::args;
use crate::domain::tool::ToolContext;
use serde_json::Value;
use sintra_browser::{BrowserError, Drag, Element, Point, TabId, TabOwner, Target, WaitFor};
use std::time::Duration;

/// Default `browser.wait` timeout for text or a selector.
const DEFAULT_WAIT: Duration = Duration::from_secs(10);
/// Default scroll: most of one 800-pixel screen.
const DEFAULT_SCROLL: f64 = 600.0;

/// Whose tabs a call reaches: the conversation's, or the person's when the
/// turn keeps no conversation.
pub(crate) fn owner(ctx: &ToolContext) -> TabOwner {
    match &ctx.conversation {
        Some(conversation) => TabOwner::new(conversation.clone()),
        None => TabOwner::new(format!("person:{}", ctx.principal.id)),
    }
}

/// The `tab` argument.
pub(crate) fn tab(args: &Value) -> Option<TabId> {
    args::optional_text(args, "tab").map(TabId::parse)
}

/// The `ref` or `selector` argument.
pub(super) fn element(args: &Value) -> Result<Option<Element>, BrowserError> {
    let r#ref = args
        .get("ref")
        .and_then(Value::as_u64)
        .map(|n| u32::try_from(n).unwrap_or(u32::MAX));
    Element::from_parts(r#ref, args::optional_text(args, "selector"))
}

/// The point named by `x` and `y`, or `fx` and `fy`, when both are given.
fn pair(args: &Value, x: &str, y: &str) -> Option<Point> {
    let x = args.get(x).and_then(Value::as_f64)?;
    let y = args.get(y).and_then(Value::as_f64)?;
    Some(Point { x, y })
}

/// A click or drag end: `ref` or `selector` with an optional `x,y` or
/// `fx,fy` inside it, or a viewport `x,y`.
pub(super) fn target(args: &Value) -> Result<Target, BrowserError> {
    Target::from_parts(element(args)?, pair(args, "x", "y"), pair(args, "fx", "fy"))
}

/// The `from`, `to` and `steps` arguments of `browser.drag`.
pub(super) fn drag(args: &Value) -> Result<Drag, BrowserError> {
    let end = |key: &str| {
        let value = args
            .get(key)
            .filter(|v| v.is_object())
            .ok_or_else(|| BrowserError::Invalid(format!("{key} is required")))?;
        target(value)
    };
    let steps = args
        .get("steps")
        .and_then(Value::as_u64)
        .map(|n| u32::try_from(n).unwrap_or(u32::MAX));
    Drag::new(end("from")?, end("to")?, steps)
}

/// The `selector` of `browser.inspect`, length-checked like any selector.
pub(super) fn inspected(args: &Value) -> Result<String, BrowserError> {
    match Element::from_parts(None, Some(required(args, "selector")?))? {
        Some(Element::Selector(selector)) => Ok(selector),
        _ => Err(BrowserError::Invalid("selector is required".into())),
    }
}

/// The `pixels` argument of `browser.scroll`.
pub(super) fn pixels(args: &Value) -> f64 {
    args.get("pixels")
        .and_then(Value::as_f64)
        .filter(|p| p.is_finite())
        .unwrap_or(DEFAULT_SCROLL)
}

/// What `browser.wait` waits for and for how long.
pub(super) fn wait(args: &Value) -> Result<(WaitFor, Duration), BrowserError> {
    let what = WaitFor::from_parts(
        args.get("text").and_then(Value::as_str),
        args::optional_text(args, "selector"),
        args.get("ms").and_then(Value::as_u64),
    )?;
    let timeout = args
        .get("timeout_ms")
        .and_then(Value::as_u64)
        .map_or(DEFAULT_WAIT, Duration::from_millis);
    Ok((what, timeout))
}

/// A required text argument.
pub(super) fn required<'a>(args: &'a Value, key: &str) -> Result<&'a str, BrowserError> {
    args::optional_text(args, key)
        .ok_or_else(|| BrowserError::Invalid(format!("{key} is required")))
}
