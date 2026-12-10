//! Long-term memory.
//!
//! Each person (a principal: the `acl.toml` person id, or the guest id of a
//! channel account) has short [`Fact`]s and a structured [`Profile`]: home
//! city, time zone, how to address them, reply tone and length. The
//! [`MemoryService`] stores them through a [`MemoryStore`], refuses secrets,
//! merges duplicates and keeps a cap per person; [`MemoryPrompt`] turns them
//! into a short system-prompt block for the person who is speaking, and only
//! that person. [`SharedContext`] logs each person's exchanges, so a turn
//! in one conversation sees what they said lately in the others.

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::prompt::MemoryPrompt;
pub use application::render;
pub use application::service::{MemoryService, Remembered, TimezoneFallback};
pub use application::settings::MemorySettings;
pub use application::shared_context::{Exchange, Listener, SharedContext};
pub use domain::fact::{Fact, FactId, FactSource, NewFact};
pub use domain::profile::{AddressForm, Profile, ProfileField, ReplyLength};
pub use domain::recent::{Here, RecentLog, RecentMessage, Speaker};
pub use domain::selector::Selector;
pub use domain::sensitive::refuse_sensitive;
pub use domain::store::{MemoryStore, PersonSummary};
pub use domain::terms::search_terms;
pub use infrastructure::in_memory::InMemoryStore;
pub use infrastructure::in_memory_recent::InMemoryRecent;
