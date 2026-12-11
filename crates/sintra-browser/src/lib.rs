//! The built-in browser.
//!
//! A real Chrome or Chromium (over the DevTools protocol, launched or
//! attached to) or Firefox (over WebDriver BiDi) runs with a persistent
//! profile, so cookies and sign-ins outlive restarts. Each conversation
//! owns its tabs. The model reads a page as a compact text snapshot with
//! numbered elements and acts on those numbers; the owner watches and
//! steers a tab from the dashboard's live view, for example to pass a human
//! check. Every navigation passes a [`NavigationPolicy`]. Nothing here
//! hides that the browser is automated.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::service::BrowserService;
pub use domain::error::BrowserError;
pub use domain::pointer::Drag;
pub use domain::policy::NavigationPolicy;
pub use domain::ports::NavigationGuard;
pub use domain::settings::BrowserSettings;
pub use domain::snapshot::PageSnapshot;
pub use domain::tab::{Access, TabId, TabOwner, TabView};
pub use domain::target::{Element, LiveInput, Offset, Point, Target, WaitFor};
pub use infrastructure::engine::browser_installed;
pub use sintra_config::BrowserEngine;
