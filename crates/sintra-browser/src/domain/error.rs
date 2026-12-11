//! Why a browser action failed.

use sintra_shared::{DomainError, ErrorKind};

/// Errors of the browser. Messages go to the model and the dashboard, so
/// they never carry page content or typed text.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum BrowserError {
    /// `[browser] enabled` is off.
    #[error("the built-in browser is off; set [browser] enabled = true")]
    Disabled,
    /// The browser could not be started or reached.
    #[error("the browser could not start: {0}")]
    Launch(String),
    /// The browser or the program that drives it is not installed.
    #[error("{program} was not found; {hint}")]
    NotInstalled {
        /// What is missing, such as `Firefox` or `geckodriver`.
        program: String,
        /// How to install it.
        hint: String,
    },
    /// The conversation has no tab yet.
    #[error("no tab is open here; open a page with browser.open first")]
    NoTab,
    /// No tab of this id belongs to the caller.
    #[error("no tab {0} is open here; see browser.tabs")]
    UnknownTab(String),
    /// `max_tabs` tabs are open.
    #[error("{0} tabs are open, the most allowed; close one with browser.close")]
    TooManyTabs(usize),
    /// The address may not be opened.
    #[error("this address may not be opened: {0}")]
    Refused(String),
    /// The ref or selector matches nothing on the page now.
    #[error("{0} matches nothing now; take a new browser.snapshot")]
    NoElement(String),
    /// A wait ran out.
    #[error("{0}")]
    Timeout(String),
    /// `browser.eval` is off in the configuration.
    #[error("running JavaScript is off; set [browser] allow_eval = true")]
    EvalDisabled,
    /// The arguments make no sense.
    #[error("{0}")]
    Invalid(String),
    /// The page or the protocol failed.
    #[error("the page did not answer: {0}")]
    Page(String),
}

impl BrowserError {
    /// A key name no engine knows.
    pub fn unknown_key(key: &str) -> Self {
        Self::Invalid(format!(
            "unknown key {key:?}; use names like Enter, Tab, Escape, ArrowUp, Backspace or a single character"
        ))
    }
}

impl From<BrowserError> for DomainError {
    fn from(error: BrowserError) -> Self {
        let kind = match error {
            BrowserError::Disabled
            | BrowserError::Launch(_)
            | BrowserError::NotInstalled { .. }
            | BrowserError::Page(_) => ErrorKind::Unavailable,
            BrowserError::NoTab | BrowserError::UnknownTab(_) | BrowserError::NoElement(_) => {
                ErrorKind::NotFound
            }
            BrowserError::Refused(_) | BrowserError::EvalDisabled => ErrorKind::Forbidden,
            BrowserError::TooManyTabs(_) | BrowserError::Timeout(_) | BrowserError::Invalid(_) => {
                ErrorKind::Invalid
            }
        };
        DomainError::new(kind, error.to_string())
    }
}
