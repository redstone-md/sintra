//! Shared kernel used by every Sintra domain crate.
//!
//! Only types that two or more domains need live here.

pub mod domain;

pub use domain::error::{DomainError, ErrorKind};
pub use domain::ids::{ChannelId, ConversationId, PrincipalId, SessionKey};
pub use domain::locale::Locale;
pub use domain::origin::Origin;
pub use domain::state::{SavedState, StateStore};
