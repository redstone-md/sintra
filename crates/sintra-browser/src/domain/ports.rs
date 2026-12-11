//! What the browser needs from the rest of Sintra, and what it needs from
//! an engine: Chrome over the DevTools protocol or Firefox over WebDriver
//! BiDi. The use cases drive pages only through these traits.

use crate::domain::error::BrowserError;
use crate::domain::pointer::PointerStep;
use crate::domain::target::Point;
use async_trait::async_trait;
use std::sync::Arc;
use tokio::sync::mpsc::UnboundedReceiver;
use url::Url;

/// Decides whether an address that no configured host rule covers may be
/// opened. Sintra's implementation refuses private, local and reserved
/// addresses, the same guard `web.fetch` uses.
#[async_trait]
pub trait NavigationGuard: Send + Sync {
    /// `Ok` when `url` may be opened, else the reason for the model.
    async fn check(&self, url: &Url) -> Result<(), String>;
}

/// Where a script runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum World {
    /// Sintra's isolated world: the page's DOM without its JavaScript, so
    /// the page neither sees Sintra's scripts nor changes what they read.
    Isolated,
    /// The page's own JavaScript, for `browser.eval`.
    Page,
}

/// One tab of a running browser. Every document request of the tab has
/// already passed the navigation policy before the engine hands it out.
#[async_trait]
pub trait PageDriver: Send + Sync + std::fmt::Debug {
    /// The engine's id of the tab; popups name their opener by it.
    fn id(&self) -> &str;

    /// Opens `url` and waits for it to load.
    async fn navigate(&self, url: &str) -> Result<(), BrowserError>;

    /// Runs `script` in `world`, awaiting a promise, and returns its value
    /// as JSON. A thrown exception is a [`BrowserError::Page`].
    async fn evaluate(&self, script: &str, world: World)
    -> Result<serde_json::Value, BrowserError>;

    /// The title and address, empty when the page cannot say.
    async fn title_and_url(&self) -> (String, String);

    /// Runs pointer `steps` with the left button as trusted input, points
    /// in viewport CSS pixels: CDP `Input.dispatchMouseEvent` on Chrome,
    /// `input.performActions` on Firefox.
    async fn pointer(&self, steps: &[PointerStep]) -> Result<(), BrowserError>;

    /// Types `text`, any script included, into the focused element.
    async fn insert_text(&self, text: &str) -> Result<(), BrowserError>;

    /// Presses and releases one key by its `KeyboardEvent.key` name; an
    /// unknown name is [`BrowserError::unknown_key`].
    async fn press(&self, key: &str) -> Result<(), BrowserError>;

    /// A mouse wheel turn of `dy` CSS pixels at `at`.
    async fn wheel(&self, at: Point, dy: f64) -> Result<(), BrowserError>;

    /// The viewport as a JPEG.
    async fn screenshot(&self) -> Result<Vec<u8>, BrowserError>;

    /// Closes the tab and stops guarding it.
    async fn close(&self);
}

/// A tab a page opened itself (a popup, `target=_blank`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Popup {
    /// The engine's id of the new tab.
    pub id: String,
    /// [`PageDriver::id`] of the tab that opened it.
    pub opener: String,
}

/// A running browser of one engine.
#[async_trait]
pub trait BrowserSession: Send + Sync {
    /// Whether the connection to the browser is still up.
    fn alive(&self) -> bool;

    /// A new blank tab behind the navigation policy.
    async fn new_page(&self) -> Result<Arc<dyn PageDriver>, BrowserError>;

    /// The tabs pages open themselves from now on; called once.
    async fn popups(&self) -> Result<UnboundedReceiver<Popup>, BrowserError>;

    /// Takes over a popup's tab behind the navigation policy.
    async fn adopt(&self, popup: &Popup) -> Result<Arc<dyn PageDriver>, BrowserError>;

    /// Quits a launched browser; an attached one is left running.
    async fn shutdown(self: Box<Self>);
}
