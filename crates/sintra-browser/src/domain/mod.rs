//! What the browser is about, free of any engine's protocol: tabs and who
//! owns them, where an action lands, page snapshots, which hosts may be
//! opened and the ports an engine implements.

pub mod error;
pub mod hosts;
pub mod policy;
pub mod ports;
pub mod registry;
pub mod settings;
pub mod snapshot;
pub mod tab;
pub mod target;
