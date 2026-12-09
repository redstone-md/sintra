//! Agent turns against a scripted provider.

use crate::{Agent, AgentOptions, StepStatus};
use serde_json::json;
use sintra_identity::{AclPolicy, Assurance, Principal, Role as AclRole, ToolGate};
use sintra_llm::{
    Completion, CompletionRequest, Message, Provider, ProviderChain, ProviderError, Role, ToolCall,
};
use sintra_shared::{Locale, PrincipalId};
use sintra_tools::{ToolContext, ToolRegistry, register_builtin};
use std::sync::{Arc, Mutex};

/// Answers with the queued completions and records what it was asked.
struct Scripted {
    replies: Mutex<Vec<Completion>>,
    seen_tools: Mutex<Vec<(usize, bool)>>,
}

#[async_trait::async_trait]
impl Provider for Scripted {
    fn name(&self) -> &str {
        "scripted"
    }

    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        self.seen_tools
            .lock()
            .unwrap()
            .push((request.tools.len(), request.forbid_tool_calls));
        Ok(self.replies.lock().unwrap().remove(0))
    }
}

fn call(name: &str) -> Completion {
    Completion {
        tool_calls: vec![ToolCall {
            id: "c1".into(),
            name: name.into(),
            arguments: json!({}),
        }],
        ..Completion::default()
    }
}

fn text(reply: &str) -> Completion {
    Completion {
        text: reply.into(),
        ..Completion::default()
    }
}

fn setup(policy: &str, replies: Vec<Completion>) -> (Agent, ProviderChain, Arc<Scripted>) {
    let mut registry = ToolRegistry::new(ToolGate::new(AclPolicy::from_toml(policy).unwrap()));
    register_builtin(&mut registry);
    let provider = Arc::new(Scripted {
        replies: Mutex::new(replies),
        seen_tools: Mutex::new(Vec::new()),
    });
    let chain = ProviderChain::new(vec![provider.clone() as Arc<dyn Provider>]);
    (
        Agent::new(Arc::new(registry), AgentOptions::default()),
        chain,
        provider,
    )
}

fn owner() -> ToolContext {
    ToolContext {
        principal: Principal {
            id: PrincipalId::new("owner"),
            roles: vec![AclRole::new("owner")],
            locale: Locale::Ru,
        },
        assurance: Assurance::Account,
        audience: 1,
    }
}

const OWNER_ALL: &str = "[[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n";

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
        provider.seen_tools.lock().unwrap()[0].0,
        0,
        "denied tools are not offered"
    );
    assert_eq!(reply.steps[0].status, StepStatus::Denied);
}

#[tokio::test]
async fn a_model_stuck_calling_tools_is_made_to_answer_without_a_crash() {
    let options = AgentOptions {
        max_tool_rounds: 2,
        ..AgentOptions::default()
    };
    // The third reply ignores the ban on tool calls; it must not run or panic.
    let replies = vec![call("time.now"), call("time.now"), call("time.now")];
    let (_, chain, provider) = setup(OWNER_ALL, replies);
    let mut registry = ToolRegistry::new(ToolGate::new(AclPolicy::from_toml(OWNER_ALL).unwrap()));
    register_builtin(&mut registry);
    let agent = Agent::new(Arc::new(registry), options);
    let mut history = Vec::new();
    let reply = agent
        .run(&chain, &owner(), &mut history, "loop")
        .await
        .unwrap();

    assert_eq!(reply.steps.len(), 2);
    assert_eq!(
        *provider.seen_tools.lock().unwrap(),
        [(1, false), (1, false), (1, true)]
    );
    let last = history.last().unwrap();
    assert!(!last.content.is_empty(), "an empty answer is never stored");
}
