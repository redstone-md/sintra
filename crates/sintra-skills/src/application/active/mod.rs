//! Skills switched on in a conversation: kept per conversation, put in the
//! prompt of each of its turns, and switched off by the model, `/clear` or
//! the dashboard.

pub mod deactivate_tool;
pub mod prompt;
pub mod store;

#[cfg(test)]
mod tests;
