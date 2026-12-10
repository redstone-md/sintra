//! A persona skill switched on in a conversation outlives its tool result.

use super::deactivate_tool::SkillsDeactivate;
use super::prompt::ActiveSkillsPrompt;
use super::store::ActiveSkills;
use crate::{SkillCatalog, SkillsRead};
use serde_json::{Value, json};
use sintra_agent::{
    Agent, AgentOptions, ContextOptions, HistoryStore, SessionStore, SqliteHistory,
};
use sintra_identity::{AclPolicy, Assurance, Principal, Role as AclRole, ToolGate};
use sintra_llm::{
    Completion, CompletionRequest, Provider, ProviderChain, ProviderError, Role, ToolCall,
};
use sintra_shared::{Locale, PrincipalId};
use sintra_tools::{ToolContext, ToolRegistry};
use std::sync::{Arc, Mutex};

const MARKER: &str = "Talk like a rude pirate";
const KEY: &str = "discord:room";

/// Answers summary requests with a summary and others from the script.
struct Scripted {
    replies: Mutex<Vec<Completion>>,
    requests: Mutex<Vec<CompletionRequest>>,
}

#[async_trait::async_trait]
impl Provider for Scripted {
    fn name(&self) -> &str {
        "scripted"
    }

    async fn complete(&self, request: &CompletionRequest) -> Result<Completion, ProviderError> {
        if request.messages[0]
            .content
            .starts_with("Summarize the conversation")
        {
            return Ok(answer("They chatted."));
        }
        self.requests.lock().unwrap().push(request.clone());
        Ok(self.replies.lock().unwrap().remove(0))
    }
}

fn answer(text: &str) -> Completion {
    Completion {
        text: text.into(),
        ..Completion::default()
    }
}

fn call(name: &str, arguments: Value) -> Completion {
    Completion {
        tool_calls: vec![ToolCall {
            id: "c1".into(),
            name: name.into(),
            arguments,
        }],
        ..Completion::default()
    }
}

fn owner() -> ToolContext {
    ToolContext {
        principal: Principal {
            id: PrincipalId::new("owner"),
            roles: vec![AclRole::new("owner")],
            locale: Locale::Ru,
        },
        assurance: Assurance::Account,
        audience: 3,
        origin: None,
        conversation: Some(KEY.into()),
    }
}

/// Whether the active skill's text was in the system part of `request`.
fn persona_in(request: &CompletionRequest) -> bool {
    request
        .messages
        .iter()
        .any(|m| m.role == Role::System && m.content.contains(MARKER))
}

#[tokio::test]
async fn an_active_skill_survives_trimming_and_summaries_until_switched_off() {
    let dir = tempfile::tempdir().unwrap();
    let skill = dir.path().join("rude");
    std::fs::create_dir_all(&skill).unwrap();
    let text = format!("---\nname: rude\ndescription: Rude banter\n---\n{MARKER}.");
    std::fs::write(skill.join("SKILL.md"), text).unwrap();
    let catalog =
        Arc::new(SkillCatalog::new(Some(dir.path().to_path_buf()), None).without_builtins());
    let db = SqliteHistory::open(&dir.path().join("sintra.db"), 4, 40).unwrap();
    let active = Arc::new(ActiveSkills::new(Arc::new(db.state())));
    let policy = AclPolicy::from_toml("[[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n").unwrap();
    let mut tools = ToolRegistry::new(ToolGate::new(policy));
    tools.register(Arc::new(SkillsRead::new(
        catalog.clone(),
        Some(active.clone()),
    )));
    tools.register(Arc::new(SkillsDeactivate::new(active.clone())));
    let options = AgentOptions {
        context: ContextOptions {
            budget_tokens: Some(150),
            soft_percent: 0,
            ..ContextOptions::default()
        },
        summary_keep_messages: 2,
        ..AgentOptions::default()
    };
    let agent = Agent::new(Arc::new(tools), options).with_turn_context(Arc::new(
        ActiveSkillsPrompt::new(active.clone(), catalog, 1_000),
    ));
    let mut replies = vec![call("skills.read", json!({"name": "rude"})), answer("Arr.")];
    replies.extend((0..6).map(|i| answer(&format!("reply {i} {}", "x".repeat(200)))));
    replies.extend([
        call("skills.deactivate", json!({"name": "rude"})),
        answer("Off."),
    ]);
    replies.push(answer("Plain."));
    let provider = Arc::new(Scripted {
        replies: Mutex::new(replies),
        requests: Mutex::new(Vec::new()),
    });
    let chain = ProviderChain::new(vec![provider.clone() as Arc<dyn Provider>]);
    let store = SessionStore::new(4, 6);
    let turn = async |text: &str| {
        let mut history = store.history(KEY).await.unwrap();
        agent
            .run(&chain, &owner(), &mut history, text)
            .await
            .unwrap();
        store.save(KEY, history).await.unwrap();
    };

    turn("включи режим rude").await;
    for i in 0..6 {
        turn(&format!("message {i}")).await;
    }
    let history = store.history(KEY).await.unwrap();
    assert!(
        history.iter().all(|m| m.role != Role::Tool),
        "the skill's tool result left the history"
    );
    assert!(
        history[0].content.contains("They chatted."),
        "it was summarized"
    );
    let requests = provider.requests.lock().unwrap().clone();
    assert!(
        persona_in(requests.last().unwrap()),
        "the skill is still in the prompt"
    );
    assert_eq!(active.names(KEY).await.unwrap(), ["rude"]);

    turn("выключи режим rude").await;
    turn("hi").await;
    let requests = provider.requests.lock().unwrap().clone();
    assert!(!persona_in(requests.last().unwrap()));
    assert!(active.names(KEY).await.unwrap().is_empty());
}
