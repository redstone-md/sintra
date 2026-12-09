//! The agent loop.
//!
//! One turn sends the conversation and the tools the principal may use to the
//! LLM chain, runs the tool calls the model asks for through the ACL, and repeats
//! until the model answers in text.

pub mod application;
pub mod domain;

pub use application::agent::{Agent, AgentOptions};
pub use application::sessions::SessionStore;
pub use domain::reply::{AgentReply, Step, StepStatus};
