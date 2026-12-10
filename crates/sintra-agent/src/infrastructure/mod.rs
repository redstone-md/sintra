//! Storage adapters.

mod sqlite_db;
pub mod sqlite_history;
pub mod sqlite_jobs;
pub mod sqlite_memory;
mod sqlite_memory_schema;
pub mod sqlite_recent;
pub mod sqlite_state;
pub mod sqlite_watches;

#[cfg(test)]
mod sqlite_history_tests;
#[cfg(test)]
mod sqlite_jobs_tests;
#[cfg(test)]
mod sqlite_memory_tests;
#[cfg(test)]
mod sqlite_recent_tests;
#[cfg(test)]
mod sqlite_state_tests;
#[cfg(test)]
mod sqlite_watches_tests;
