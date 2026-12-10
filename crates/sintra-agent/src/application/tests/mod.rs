//! Agent turns against a scripted provider.

mod background;
mod context;
mod events;
mod turns;

use crate::{Agent, AgentOptions};
use serde_json::json;
use sintra_identity::{AclPolicy, Assurance, Principal, Role as AclRole, ToolGate};
use sintra_llm::{Completion, CompletionRequest, Provider, ProviderChain, ProviderError, ToolCall};
use sintra_shared::{Locale, PrincipalId};
use sintra_tools::{ToolContext, ToolRegistry, register_builtin};
use std::sync::{Arc, Mutex};

/// Answers with the queued outcomes and records what it was asked.
struct Scripted {
    outcomes: Mutex<Vec<Result<Completion, ProviderError>>>,
    requests: Mutex<Vec<CompletionRequest>>,
}

impl Scripted {
    /// Tool count and the tool ban of each request.
    fn seen_tools(&self) -> Vec<(usize, bool)> {
        self.requests
            .lock()
            .unwrap()
            .iter()
            .map(|r| (r.tools.len(), r.forbid_tool_calls))
            .collect()
    }

    fn requests(&self) -> Vec<CompletionRequest> {
        self.requests.lock().unwrap().clone()
    }
}

#[async_trait::async_trait]
impl Provider for Scripted {
    fn name(&self) -> &str {
        "scripted"
    }

    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        self.requests.lock().unwrap().push(request.clone());
        self.outcomes.lock().unwrap().remove(0)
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
    let outcomes = replies.into_iter().map(Ok).collect();
    setup_with(AgentOptions::default(), policy, outcomes)
}

fn setup_with(
    options: AgentOptions,
    policy: &str,
    outcomes: Vec<Result<Completion, ProviderError>>,
) -> (Agent, ProviderChain, Arc<Scripted>) {
    let mut registry = ToolRegistry::new(ToolGate::new(AclPolicy::from_toml(policy).unwrap()));
    register_builtin(&mut registry);
    let provider = Arc::new(Scripted {
        outcomes: Mutex::new(outcomes),
        requests: Mutex::new(Vec::new()),
    });
    let chain = ProviderChain::new(vec![provider.clone() as Arc<dyn Provider>]);
    (Agent::new(Arc::new(registry), options), chain, provider)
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
        origin: None,
        conversation: None,
    }
}

const OWNER_ALL: &str = "[[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n";
