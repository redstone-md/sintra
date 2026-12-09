//! Why the catalogue could not answer.

/// Errors of the model catalogue.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum CatalogError {
    /// No preset has this id.
    #[error("unknown preset {0}")]
    UnknownPreset(String),
    /// The remote catalogue failed and nothing is cached.
    #[error("model catalogue unavailable: {0}")]
    Unavailable(String),
}
