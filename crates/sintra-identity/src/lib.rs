//! Identity and access control.
//!
//! Every inbound event is resolved to a [`Principal`] with an [`Assurance`] level
//! before the agent sees it, and every tool call passes the [`ToolGate`].

pub mod application;
pub mod domain;

pub use application::gate::ToolGate;
pub use domain::assurance::Assurance;
pub use domain::policy::{AclPolicy, Confirm, PolicyError, Rule};
pub use domain::principal::{Principal, Role};
pub use domain::request::{AccessRequest, Decision};
