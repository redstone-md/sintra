//! Summaries written after a turn, without holding up the next one.

use super::{OWNER_ALL, owner};
use crate::{Agent, AgentOptions, ContextOptions};
use sintra_identity::{AclPolicy, ToolGate};
use sintra_llm::{
    Completion, CompletionRequest, Message, Provider, ProviderChain, ProviderError, Role,
};
use sintra_tools::ToolRegistry;
use std::sync::Arc;
use tokio::sync::Semaphore;

/// Holds summary requests until a permit is added; answers turns at once.
struct Gated(Semaphore);

#[async_trait::async_trait]
impl Provider for Gated {
    fn name(&self) -> &str {
        "gated"
    }

    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        let summary = request.messages[0].content.starts_with("Summarize");
        if summary {
            self.0.acquire().await.unwrap().forget();
        }
        Ok(Completion {
            text: if summary {
                "Alex plays chess as white."
            } else {
                "ok"
            }
            .into(),
            ..Completion::default()
        })
    }
}

fn exchanges(count: usize) -> Vec<Message> {
    (0..count)
        .flat_map(|i| {
            [
                Message::text(Role::User, format!("move {i}")),
                Message::text(Role::Assistant, format!("reply {i}")),
            ]
        })
        .collect()
}

#[tokio::test]
async fn a_background_summary_never_blocks_a_turn_and_is_swapped_in_later() {
    let options = AgentOptions {
        context: ContextOptions {
            budget_tokens: Some(10_000),
            soft_percent: 50,
            max_messages: 10,
            ..ContextOptions::default()
        },
        summary_keep_messages: 2,
        ..AgentOptions::default()
    };
    let gate = ToolGate::new(AclPolicy::from_toml(OWNER_ALL).unwrap());
    let agent = Agent::new(Arc::new(ToolRegistry::new(gate)), options);
    let provider = Arc::new(Gated(Semaphore::new(0)));
    let chain = Arc::new(ProviderChain::new(vec![
        provider.clone() as Arc<dyn Provider>
    ]));
    let mut history = exchanges(2);
    assert!(
        agent
            .compact_later("k", chain.clone(), &owner(), &history)
            .is_none(),
        "under the soft limit nothing starts"
    );

    let mut history_long = exchanges(4);
    let task = agent
        .compact_later("k", chain.clone(), &owner(), &history_long)
        .expect("over half of history_messages");
    // The summary is stuck at the provider, yet the next turn runs.
    agent
        .run(&chain, &owner(), &mut history_long, "next")
        .await
        .unwrap();
    assert!(!agent.take_ready_summary("k", &mut history_long));

    provider.0.add_permits(1);
    task.await.unwrap();
    assert!(agent.take_ready_summary("k", &mut history_long));
    assert_eq!(history_long[0].role, Role::System);
    assert!(
        history_long[0]
            .content
            .ends_with("Alex plays chess as white.")
    );
    let rest: Vec<&str> = history_long[1..]
        .iter()
        .map(|m| m.content.as_str())
        .collect();
    assert_eq!(rest, ["move 3", "reply 3", "next", "ok"]);

    // A summary of messages the history no longer starts with is dropped.
    history = exchanges(4);
    let task = agent.compact_later("k", chain, &owner(), &history).unwrap();
    provider.0.add_permits(1);
    task.await.unwrap();
    history.remove(0);
    assert!(!agent.take_ready_summary("k", &mut history));
    assert_eq!(history.len(), 7);
}
