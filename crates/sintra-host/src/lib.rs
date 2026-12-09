//! Channel host.
//!
//! [`ChannelHost`] receives events from chat adapters, resolves the sender in
//! the `acl.toml` directory, runs one agent turn per conversation at a time,
//! keeps the history and sends the reply back. [`ChannelSupervisor`] starts,
//! stops and restarts adapters as `[channels]` and the bot tokens change, and
//! publishes their state on a [`ChannelStatusBoard`].

pub mod application;
pub mod domain;

pub use application::host::ChannelHost;
pub use application::registry::ChannelRegistry;
pub use application::status_board::ChannelStatusBoard;
pub use application::supervisor::ChannelSupervisor;
pub use domain::chain_source::ChainSource;
pub use domain::notice::Notice;
pub use domain::status::{ChannelState, ChannelStatus};
