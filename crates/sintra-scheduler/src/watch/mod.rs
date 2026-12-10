//! Watches: hooks the agent sets on a web address so it reacts on its own.
//!
//! A [`Watch`](domain::watch::Watch) polls one address at an interval,
//! extracts the part that matters (a JSON pointer, a CSS selector, a regex or
//! the readable text) and, when that part changes, runs an agent turn in the
//! conversation where it was asked, as the person who asked. Watches expire
//! after their lifetime and stop after repeated failed checks.

pub mod application;
pub mod domain;
pub mod infrastructure;
