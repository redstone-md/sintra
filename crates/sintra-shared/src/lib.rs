//! Shared kernel used by every Sintra domain crate.
//!
//! Only types that two or more domains need live here.

pub mod domain;
pub mod infrastructure;

pub use domain::abbreviations::{
    ABBREVIATIONS, Abbreviation, abbreviation, abbreviation_at_end, ends_sentence, sentences,
};
pub use domain::error::{DomainError, ErrorKind};
pub use domain::ids::{ChannelId, ConversationId, PrincipalId, SessionKey};
pub use domain::locale::Locale;
pub use domain::markup::scan::{Extracted, MarkupBlock, MarkupScanner};
pub use domain::markup::syntax::MarkupFormat;
pub use domain::origin::Origin;
pub use domain::state::{SavedState, StateStore};
pub use infrastructure::atomic::write_atomic;
