//! Channel host.
//!
//! [`ChannelHost`] receives events from chat adapters, resolves the sender in
//! the `acl.toml` directory, runs one agent turn per conversation at a time,
//! keeps the history and sends the reply back. [`ChannelSupervisor`] starts,
//! stops and restarts adapters as `[channels]` and the bot tokens change, and
//! publishes their state on a [`ChannelStatusBoard`]. [`CommandService`]
//! answers `/help`, `/clear`, `/stop`, `/context`, `/btw`, `/model`,
//! `/status` and `/reminders` before the agent, for the channels and the
//! dashboard. Timer phrases are answered by the scheduler without the agent;
//! [`ChannelDelivery`] and [`AgentTasks`] connect the scheduler to the
//! channels and the agent.

pub mod application;
pub mod domain;

pub use application::commands::{CommandOutput, CommandService, MODEL_CAPABILITY, TurnGuard};
pub use application::delivery::ChannelDelivery;
pub use application::expressive::ExpressivePrompt;
pub use application::host::{ChannelHost, ProactiveTurn};
pub use application::registry::ChannelRegistry;
pub use application::status_board::ChannelStatusBoard;
pub use application::supervisor::ChannelSupervisor;
pub use application::tasks::AgentTasks;
pub use domain::chain_source::ChainSource;
pub use domain::command::Command;
pub use domain::command_reply::CommandReply;
pub use domain::notice::Notice;
pub use domain::report::{ContextReport, ModelChoice, ModelLabel, StatusReport};
pub use domain::status::{ChannelState, ChannelStatus};
