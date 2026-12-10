//! Notes and lists over an in-memory state store.

use super::{ListKind, ListTool, NoteKind, NoteTool, PersonalStore};
use crate::domain::tool::{Tool, ToolContext};
use async_trait::async_trait;
use serde_json::json;
use sintra_identity::{Assurance, Principal};
use sintra_shared::{DomainError, Locale, PrincipalId, SavedState, StateStore};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[derive(Default)]
struct Memory(Mutex<BTreeMap<(String, String), String>>);

#[async_trait]
impl StateStore for Memory {
    async fn load(&self, scope: &str, _: Option<Duration>) -> Result<Vec<SavedState>, DomainError> {
        let map = self.0.lock().unwrap();
        Ok(map
            .iter()
            .filter(|((s, _), _)| s == scope)
            .map(|((_, key), value)| SavedState {
                key: key.clone(),
                value: value.clone(),
                age: Duration::ZERO,
            })
            .collect())
    }

    async fn save(&self, scope: &str, key: &str, value: String) -> Result<(), DomainError> {
        self.0
            .lock()
            .unwrap()
            .insert((scope.into(), key.into()), value);
        Ok(())
    }

    async fn remove(&self, scope: &str, key: &str) -> Result<(), DomainError> {
        self.0.lock().unwrap().remove(&(scope.into(), key.into()));
        Ok(())
    }
}

fn ctx(id: &str, locale: Locale) -> ToolContext {
    ToolContext {
        principal: Principal {
            id: PrincipalId::new(id),
            roles: Vec::new(),
            locale,
        },
        assurance: Assurance::Account,
        audience: 1,
        origin: None,
        conversation: None,
    }
}

#[tokio::test]
async fn lists_belong_to_their_owner_and_match_inflected_items() {
    let store = PersonalStore::new(Arc::new(Memory::default()));
    let list = |kind| ListTool::new(kind, store.clone());
    let alex = ctx("alex", Locale::Ru);
    let out = list(ListKind::Add)
        .call(
            &alex,
            json!({"list": "список покупок", "items": ["молоко", "хлеб"]}),
        )
        .await
        .unwrap();
    assert_eq!(
        out.content,
        "«список покупок»: добавлено молоко, хлеб. Теперь пунктов: 2."
    );
    let again = list(ListKind::Add)
        .call(&alex, json!({"list": "покупки", "items": ["Молоко"]}))
        .await
        .unwrap();
    assert!(again.content.contains("ничего нового"), "{}", again.content);

    let sam = ctx("sam", Locale::En);
    let theirs = list(ListKind::Show).call(&sam, json!({})).await.unwrap();
    assert_eq!(
        theirs.content, "No lists yet.",
        "another person sees nothing"
    );

    let removed = list(ListKind::Remove)
        .call(
            &alex,
            json!({"list": "покупки", "items": ["молока", "масло"]}),
        )
        .await
        .unwrap();
    assert_eq!(
        removed.content,
        "«список покупок»: удалено молоко. Нет в списке: масло. Теперь пунктов: 1."
    );
    list(ListKind::Clear)
        .call(&alex, json!({"list": "покупки"}))
        .await
        .unwrap();
    let none = list(ListKind::Show).call(&alex, json!({})).await.unwrap();
    assert_eq!(none.content, "Списков пока нет.");
}

#[tokio::test]
async fn notes_are_numbered_and_deleted_by_number_or_text() {
    let store = PersonalStore::new(Arc::new(Memory::default()));
    let note = |kind| NoteTool::new(kind, store.clone());
    let me = ctx("alex", Locale::En);
    for text in [
        "Wi-Fi password is on the router",
        "Call the plumber on Monday",
    ] {
        note(NoteKind::Add)
            .call(&me, json!({ "text": text }))
            .await
            .unwrap();
    }
    let listed = note(NoteKind::List).call(&me, json!({})).await.unwrap();
    assert_eq!(
        listed.content,
        "Notes (2):\n1. Wi-Fi password is on the router\n2. Call the plumber on Monday"
    );
    let gone = note(NoteKind::Delete)
        .call(&me, json!({"text": "plumber"}))
        .await
        .unwrap();
    assert_eq!(gone.content, "Deleted note 2: Call the plumber on Monday");
    assert!(
        note(NoteKind::Delete)
            .call(&me, json!({"number": 5}))
            .await
            .is_err()
    );
    let other = note(NoteKind::List)
        .call(&ctx("sam", Locale::En), json!({}))
        .await
        .unwrap();
    assert_eq!(other.content, "No notes yet.");
}
