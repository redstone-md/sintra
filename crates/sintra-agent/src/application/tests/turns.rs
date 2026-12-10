//! Tool rounds and the ACL.

use super::{OWNER_ALL, call, owner, setup, setup_with, text};
use crate::{AgentOptions, StepStatus};
use sintra_llm::{Message, Role};

#[tokio::test]
async fn a_tool_call_runs_and_the_answer_lands_in_history() {
    let (agent, chain, _) = setup(OWNER_ALL, vec![call("time.now"), text("Сейчас 14:05.")]);
    let mut history = Vec::new();
    let reply = agent
        .run(&chain, &owner(), &mut history, "Который час?")
        .await
        .unwrap();

    assert_eq!(reply.reply, "Сейчас 14:05.");
    assert_eq!(reply.steps.len(), 1);
    assert_eq!(reply.steps[0].status, StepStatus::Ok);
    let roles: Vec<Role> = history.iter().map(|m: &Message| m.role).collect();
    assert_eq!(
        roles,
        [Role::User, Role::Assistant, Role::Tool, Role::Assistant]
    );
}

#[tokio::test]
async fn a_tool_outside_the_policy_is_hidden_and_refused() {
    let policy = "[[rules]]\nroles = [\"owner\"]\nallow = [\"media.*\"]\n";
    let (agent, chain, provider) = setup(policy, vec![call("time.now"), text("Не могу.")]);
    let reply = agent
        .run(&chain, &owner(), &mut Vec::new(), "time?")
        .await
        .unwrap();

    assert_eq!(
        provider.seen_tools()[0].0,
        0,
        "denied tools are not offered"
    );
    assert_eq!(reply.steps[0].status, StepStatus::Denied);
}

#[tokio::test]
async fn duplicate_parallel_tool_calls_run_only_once() {
    use sintra_llm::{Completion, ToolCall};

    let repeated = Completion {
        tool_calls: (0..30)
            .map(|n| ToolCall {
                id: format!("c{n}"),
                name: "time.now".into(),
                arguments: serde_json::json!({}),
            })
            .collect(),
        ..Completion::default()
    };
    let (agent, chain, _) = setup(OWNER_ALL, vec![repeated, text("готово")]);
    let reply = agent
        .run(&chain, &owner(), &mut Vec::new(), "time?")
        .await
        .unwrap();

    assert_eq!(reply.steps.len(), 1);
    assert_eq!(reply.reply, "готово");
}

#[tokio::test]
async fn a_model_stuck_calling_tools_is_made_to_answer_without_a_crash() {
    let options = AgentOptions {
        max_tool_rounds: 2,
        ..AgentOptions::default()
    };
    // The third reply ignores the ban on tool calls; it must not run or panic.
    let replies = vec![call("time.now"), call("time.now"), call("time.now")];
    let (agent, chain, provider) =
        setup_with(options, OWNER_ALL, replies.into_iter().map(Ok).collect());
    let mut history = Vec::new();
    let reply = agent
        .run(&chain, &owner(), &mut history, "loop")
        .await
        .unwrap();

    assert_eq!(reply.steps.len(), 2);
    assert_eq!(provider.seen_tools(), [(1, false), (1, false), (1, true)]);
    let last = history.last().unwrap();
    assert!(!last.content.is_empty(), "an empty answer is never stored");
}

/// Never answers, like a provider thinking for minutes.
struct Hangs;

#[async_trait::async_trait]
impl sintra_llm::Provider for Hangs {
    fn name(&self) -> &str {
        "hangs"
    }

    async fn complete(
        &self,
        _request: &sintra_llm::CompletionRequest,
    ) -> Result<sintra_llm::Completion, sintra_llm::ProviderError> {
        std::future::pending().await
    }
}

#[tokio::test]
async fn a_cancelled_turn_ends_at_once_and_leaves_history_alone() {
    let (agent, _, _) = setup(OWNER_ALL, Vec::new());
    let chain = sintra_llm::ProviderChain::new(vec![std::sync::Arc::new(Hangs) as _]);
    let cancel = tokio_util::sync::CancellationToken::new();
    let stop = cancel.clone();
    tokio::spawn(async move { stop.cancel() });
    let mut history = vec![Message::text(Role::User, "earlier")];
    let result = agent
        .run_until_cancelled(&chain, &owner(), &mut history, "think", None, &cancel)
        .await;

    assert!(matches!(result, Err(crate::TurnError::Cancelled)));
    assert_eq!(history.len(), 1);
}

#[tokio::test]
async fn unreadable_tool_markup_is_retried_once_and_never_stored() {
    let broken = text("Минуту.\n<｜DSML｜function_calls>\n<｜DSML｜invoke>сломано");
    let (agent, chain, provider) = setup(OWNER_ALL, vec![broken, text("Сейчас 14:05.")]);
    let mut history = Vec::new();
    let reply = agent
        .run(&chain, &owner(), &mut history, "Который час?")
        .await
        .unwrap();

    assert_eq!(reply.reply, "Сейчас 14:05.");
    let requests = provider.requests();
    assert_eq!(requests.len(), 2);
    let note = requests[1].messages.last().unwrap();
    assert_eq!(note.role, Role::System);
    assert!(!history.iter().any(|m| m.content.contains("DSML")));
    assert!(!history.iter().any(|m| m.role == Role::System));
}
