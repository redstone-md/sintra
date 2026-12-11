//! Identity and access control.
//!
//! Every inbound event is resolved to a [`Principal`] with an [`Assurance`] level
//! by the [`Directory`] before the agent sees it, and every tool call passes the
//! [`ToolGate`]. Both come from `acl.toml`, loaded as an [`Acl`].

pub mod application;
pub mod domain;
pub mod infrastructure;

pub use application::acl::Acl;
pub use application::acl_store::AclStore;
pub use application::gate::ToolGate;
pub use application::unknown::{MAX_UNKNOWN, UnknownAccount, UnknownAccounts};
pub use domain::account::Account;
pub use domain::acl_file::{AclFile, GuestsEntry, PersonEntry, RuleEntry};
pub use domain::assurance::Assurance;
pub use domain::directory::{Directory, GUEST_PREFIX, Person};
pub use domain::error::PolicyError;
pub use domain::policy::{AclPolicy, Confirm, Rule};
pub use domain::principal::{OWNER_ROLE, Principal, Role};
pub use domain::request::{AccessRequest, Decision};
