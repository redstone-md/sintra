//! The tools against an in-memory scheduler.

use super::register_schedule;
use crate::application::registry::ToolRegistry;
use crate::domain::tool::ToolContext;
use async_trait::async_trait;
use serde_json::{Value, json};
use sintra_identity::{Acl, Assurance, ToolGate};
use sintra_scheduler::{DeliveryPort, MemoryJobs, Route, Scheduler, SchedulerSettings, Zone};
use sintra_shared::{ChannelId, ConversationId, DomainError, Locale, Origin, PrincipalId};
use std::sync::Arc;

struct Nowhere;

#[async_trait]
impl DeliveryPort for Nowhere {
    async fn deliver(&self, _: &Route, _: &str) -> Result<(), DomainError> {
        Ok(())
    }
}

fn registry() -> ToolRegistry {
    let acl = Acl::from_toml(
        "[[people]]\nid = \"alex\"\nroles = [\"owner\"]\naccounts = [\"telegram:1\"]\n\
         [[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n",
    )
    .unwrap();
    let settings = SchedulerSettings {
        zone: Zone::parse("Europe/Moscow").unwrap(),
        ..SchedulerSettings::default()
    };
    let scheduler = Scheduler::new(
        Arc::new(MemoryJobs::default()),
        Arc::new(Nowhere),
        ToolGate::new(acl.policy.clone()),
        acl.directory,
        settings,
    );
    let mut registry = ToolRegistry::new(ToolGate::new(acl.policy));
    register_schedule(&mut registry, Arc::new(scheduler));
    registry
}

fn ctx() -> ToolContext {
    ToolContext {
        principal: sintra_identity::Principal {
            id: PrincipalId::new("alex"),
            roles: vec![sintra_identity::Role::new("owner")],
            locale: Locale::En,
        },
        assurance: Assurance::Account,
        audience: 1,
        origin: Some(Origin {
            channel: ChannelId::new("telegram"),
            conversation: ConversationId::new("1"),
            sender: "1".into(),
            voice: None,
        }),
        conversation: None,
    }
}

async fn call(registry: &ToolRegistry, name: &str, args: Value) -> Result<Value, DomainError> {
    let tool = registry.get(name).unwrap();
    let out = tool.call(&ctx(), args).await?;
    Ok(serde_json::from_str(&out.content).unwrap())
}

#[tokio::test]
async fn reminders_take_absolute_times_and_are_listed_and_cancelled() {
    let registry = registry();
    let made = call(
        &registry,
        "reminder.set",
        json!({"text": "call mom", "at": "2099-01-02T09:00:00+03:00", "every": "P1D"}),
    )
    .await;
    let made = made.unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(made["next_run"], "2099-01-02T09:00:00+03:00[Europe/Moscow]");
    assert_eq!(made["repeats"], true);
    let listed = call(&registry, "reminder.list", json!({})).await.unwrap();
    assert_eq!(listed.as_array().unwrap().len(), 1);
    let past = call(
        &registry,
        "reminder.set",
        json!({"text": "x", "at": "2001-01-01T00:00:00Z"}),
    )
    .await;
    assert!(past.is_err());
    let id = made["id"].clone();
    // A reminder id is not a timer.
    assert!(
        call(&registry, "timer.cancel", json!({"id": id}))
            .await
            .is_err()
    );
    call(&registry, "reminder.cancel", json!({"id": id}))
        .await
        .unwrap();
    let left = call(&registry, "reminder.list", json!({})).await.unwrap();
    assert_eq!(left, json!([]));
}
