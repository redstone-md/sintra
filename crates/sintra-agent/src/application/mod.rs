//! Agent use cases.

pub mod agent;
mod agent_history;
mod background;
mod compaction;
mod completion;
mod context;
pub mod options;
mod prompt;
pub mod sessions;
mod tool_runner;
mod turn_context;
mod turn_end;

#[cfg(test)]
mod tests;
