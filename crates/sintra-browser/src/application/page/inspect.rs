//! Element boxes for `browser.inspect`.

use super::{Page, js_literal};
use crate::domain::error::BrowserError;
use crate::domain::inspect::Inspection;

/// The inspect script.
const INSPECT_JS: &str = include_str!("js/inspect.js");
/// Most matches reported; a board is one element.
const MAX_MATCHES: usize = 5;
/// Most elements read: an 8x8 board with its pieces, coordinates and
/// highlights stays well under it.
const MAX_NODES: usize = 400;

impl Page {
    /// The boxes of the elements `selector` matches and of their visible
    /// descendants.
    pub async fn inspect(&self, selector: &str) -> Result<Inspection, BrowserError> {
        let script = INSPECT_JS
            .replace("__SELECTOR__", &js_literal(selector))
            .replace("__MAX_MATCHES__", &MAX_MATCHES.to_string())
            .replace("__MAX_NODES__", &MAX_NODES.to_string());
        let json: String = self.isolated(&script).await.map_err(|error| match error {
            BrowserError::Page(_) => {
                BrowserError::Invalid(format!("{selector:?} is not a valid CSS selector"))
            }
            other => other,
        })?;
        serde_json::from_str(&json).map_err(|e| BrowserError::Page(e.to_string()))
    }
}
