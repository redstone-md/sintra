//! The `/browser` requests and responses.

use serde::{Deserialize, Serialize};
use sintra_browser::{BrowserEngine, LiveInput, TabView};

/// Longest text the live view types at once.
pub const MAX_TYPED_CHARS: usize = 2_000;

/// The browser as the dashboard sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct BrowserDto {
    /// Whether `[browser] enabled` is on.
    pub enabled: bool,
    /// The configured engine.
    pub engine: BrowserEngine,
    /// Whether the browser runs now; it starts with the first tab.
    pub running: bool,
    /// Whether it runs without a window.
    pub headless: bool,
    /// The most tabs open at once.
    pub max_tabs: usize,
    /// Every open tab, oldest first.
    pub tabs: Vec<TabView>,
}

/// `POST /browser/tabs`.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenRequest {
    /// The address to open.
    pub url: String,
}

/// `POST /browser/tabs/{id}/input`: what the owner does in the live view.
/// Click coordinates are fractions of the frame, 0 to 1.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum InputRequest {
    /// A click.
    Click {
        /// 0 at the left, 1 at the right.
        x: f64,
        /// 0 at the top, 1 at the bottom.
        y: f64,
    },
    /// Text for the focused field.
    Type {
        /// The text.
        text: String,
    },
    /// One key, such as `Enter`.
    Key {
        /// The key name.
        key: String,
    },
    /// A wheel scroll in CSS pixels.
    Scroll {
        /// Positive scrolls down.
        dy: f64,
    },
}

impl InputRequest {
    /// The input, or why it is refused.
    pub fn into_input(self) -> Result<LiveInput, String> {
        let fraction = |v: f64| v.is_finite() && (0.0..=1.0).contains(&v);
        match self {
            Self::Click { x, y } if fraction(x) && fraction(y) => Ok(LiveInput::Click { x, y }),
            Self::Click { .. } => Err("x and y must be between 0 and 1".into()),
            Self::Type { text } if text.chars().count() <= MAX_TYPED_CHARS => {
                Ok(LiveInput::Type(text))
            }
            Self::Type { .. } => Err(format!(
                "text must have at most {MAX_TYPED_CHARS} characters"
            )),
            Self::Key { key } => Ok(LiveInput::Key(key)),
            Self::Scroll { dy } if dy.is_finite() => {
                Ok(LiveInput::Scroll(dy.clamp(-5_000.0, 5_000.0)))
            }
            Self::Scroll { .. } => Err("dy must be a number".into()),
        }
    }
}
