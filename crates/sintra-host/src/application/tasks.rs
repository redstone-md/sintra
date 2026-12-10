//! Runs scheduled agent tasks with the agent the channels use.

use crate::application::commands::CommandService;
use async_trait::async_trait;
use sintra_identity::Assurance;
use sintra_scheduler::{TaskPort, TaskRun};
use sintra_shared::DomainError;
use sintra_tools::ToolContext;
use std::sync::Arc;

/// History key namespace of scheduled turns; nothing is saved under it.
const KEY: &str = "schedule";

/// The [`TaskPort`] over a [`CommandService`]'s agent and chain.
pub struct AgentTasks {
    commands: Arc<CommandService>,
}

impl AgentTasks {
    /// Runs tasks with `commands`' agent.
    pub fn new(commands: Arc<CommandService>) -> Self {
        Self { commands }
    }
}

#[async_trait]
impl TaskPort for AgentTasks {
    async fn run(&self, task: TaskRun) -> Result<String, DomainError> {
        let ctx = ToolContext {
            principal: task.principal,
            assurance: Assurance::Account,
            audience: task.audience,
            origin: task.origin,
            conversation: None,
        };
        // A fresh history each time: a daily task must not grow a conversation.
        let mut history = Vec::new();
        let chain = self.commands.chain(KEY);
        self.commands
            .agent()
            .run(&chain, &ctx, &mut history, &task.prompt)
            .await
            .map(|reply| reply.reply)
            .map_err(|error| {
                DomainError::unavailable(format!("no provider answered: {}", error.kind()))
            })
    }
}
