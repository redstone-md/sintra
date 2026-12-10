//! What the browser is about, free of the DevTools protocol: tabs and who
//! owns them, where an action lands, page snapshots and which hosts may be
//! opened.

pub mod error;
pub mod hosts;
pub mod policy;
pub mod ports;
pub mod registry;
pub mod settings;
pub mod snapshot;
pub mod tab;
pub mod target;
