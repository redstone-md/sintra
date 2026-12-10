//! Watch use cases: creating, listing and cancelling them, and the runner
//! that checks them and starts turns on a change.

mod note;
pub mod runner;
pub mod service;
pub mod settings;

#[cfg(test)]
mod tests;
