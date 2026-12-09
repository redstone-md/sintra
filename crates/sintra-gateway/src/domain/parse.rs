//! The `/parse` request.

use serde::Deserialize;

/// A phrase to interpret.
#[derive(Debug, Clone, Deserialize)]
pub struct ParseRequest {
    /// The phrase, for example "Синтра, включи джаз".
    pub phrase: String,
}
