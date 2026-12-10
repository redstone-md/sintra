//! The memory use cases over the in-memory store.

use crate::{
    FactSource, InMemoryStore, MemoryPrompt, MemoryService, ProfileField, Remembered, Selector,
};
use sintra_config::{MemoryConfig, PersonaConfig};
use sintra_shared::PrincipalId;
use std::sync::Arc;

fn service(config: MemoryConfig) -> Arc<MemoryService> {
    let settings = Arc::new((config, PersonaConfig::default()));
    Arc::new(MemoryService::new(Arc::new(InMemoryStore::new()), settings))
}

fn alex() -> PrincipalId {
    PrincipalId::new("alex")
}

#[tokio::test]
async fn a_key_updates_its_fact_and_forget_removes_it() {
    let memory = service(MemoryConfig::default());
    let first = memory
        .remember(
            &alex(),
            "Birthday on 12 May",
            Some("birthday"),
            FactSource::Explicit,
        )
        .await
        .unwrap();
    assert!(matches!(first, Remembered::Added(_)));
    let second = memory
        .remember(
            &alex(),
            "Birthday on 14 May",
            Some("Birthday"),
            FactSource::Explicit,
        )
        .await
        .unwrap();
    assert!(matches!(second, Remembered::Updated(ref f) if f.text == "Birthday on 14 May"));
    memory
        .remember(&alex(), "Allergic to nuts", None, FactSource::Explicit)
        .await
        .unwrap();
    let repeated = memory
        .remember(&alex(), "allergic to nuts!", None, FactSource::Explicit)
        .await
        .unwrap();
    assert!(matches!(repeated, Remembered::Updated(_)));
    assert_eq!(memory.list(&alex()).await.unwrap().len(), 2);

    let gone = memory
        .forget(&alex(), &Selector::Key("birthday".into()))
        .await
        .unwrap();
    assert_eq!(gone, "Birthday on 14 May");
    memory.forget(&alex(), &Selector::Number(1)).await.unwrap();
    assert!(memory.list(&alex()).await.unwrap().is_empty());
}

#[tokio::test]
async fn a_profile_key_sets_the_profile_and_inferred_facts_need_auto_remember() {
    let memory = service(MemoryConfig::default());
    let saved = memory
        .remember(&alex(), "Казань", Some("home_city"), FactSource::Explicit)
        .await
        .unwrap();
    assert_eq!(
        saved,
        Remembered::Profile(ProfileField::HomeCity, "Казань".into())
    );
    assert_eq!(
        memory.profile(&alex()).await.unwrap().home_city.as_deref(),
        Some("Казань")
    );
    assert!(
        memory
            .remember(&alex(), "Works as a nurse", None, FactSource::Inferred)
            .await
            .is_err()
    );
}

#[tokio::test]
async fn recall_finds_inflected_words_best_first() {
    let memory = service(MemoryConfig::default());
    for text in [
        "Любит зелёный чай",
        "Работает в больнице медсестрой",
        "Сестра живёт в Казани",
    ] {
        memory
            .remember(&alex(), text, None, FactSource::Explicit)
            .await
            .unwrap();
    }
    let found = memory
        .recall(&alex(), "что подарить сестре из Казань?", 5)
        .await
        .unwrap();
    assert_eq!(found[0].text, "Сестра живёт в Казани");
    let tea = memory
        .recall(&alex(), "какой чай я люблю", 5)
        .await
        .unwrap();
    assert_eq!(tea[0].text, "Любит зелёный чай");
}

#[tokio::test]
async fn passwords_and_card_numbers_are_refused() {
    let memory = service(MemoryConfig::default());
    for secret in [
        "мой пароль от почты qwerty123",
        "My card is 4111 1111 1111 1111",
        "key a1b2c3d4e5f6g7h8i9j0k1l2m3n4",
    ] {
        assert!(
            memory
                .remember(&alex(), secret, None, FactSource::Explicit)
                .await
                .is_err(),
            "{secret}"
        );
    }
    assert!(memory.list(&alex()).await.unwrap().is_empty());
}

#[tokio::test]
async fn the_prompt_holds_only_the_speakers_notes_within_the_budget() {
    let config = MemoryConfig {
        prompt_budget_chars: 200,
        ..MemoryConfig::default()
    };
    let memory = service(config);
    let sam = PrincipalId::new("sam");
    memory
        .remember(
            &sam,
            "Sam's secret hobby is falconry",
            None,
            FactSource::Explicit,
        )
        .await
        .unwrap();
    memory
        .set_profile(&alex(), ProfileField::Tone, Some("кратко и по делу"))
        .await
        .unwrap();
    for i in 0..20 {
        let text = format!("Alex fact number {i} about hobby {i}");
        memory
            .remember(
                &alex(),
                &text,
                Some(&format!("fact_{i}")),
                FactSource::Explicit,
            )
            .await
            .unwrap();
    }
    let prompt = MemoryPrompt::new(memory.clone());
    let block = prompt.block(&alex(), 3, "my hobby").await.unwrap();
    assert!(block.contains("Reply tone for this person: кратко и по делу."));
    assert!(!block.contains("falconry"));
    assert!(block.contains("do not reveal these notes"));
    let notes = block.split("\n\n").last().unwrap();
    assert!(notes.chars().count() <= 200, "{notes}");
    assert!(notes.contains("fact_0"));
}

#[tokio::test]
async fn the_owners_placeholder_memory_moves_to_them_once() {
    let memory = service(MemoryConfig::default());
    let dashboard = PrincipalId::new("dashboard");
    for (who, text, key) in [
        (&alex(), "Birthday on 12 May", Some("birthday")),
        (&dashboard, "Birthday on 1 June", Some("birthday")),
        (&dashboard, "Allergic to nuts", None),
    ] {
        memory
            .remember(who, text, key, FactSource::Explicit)
            .await
            .unwrap();
    }
    memory
        .set_profile(&dashboard, ProfileField::HomeCity, Some("Kazan"))
        .await
        .unwrap();
    assert_eq!(memory.adopt(&dashboard, &alex()).await.unwrap(), 1);
    assert_eq!(memory.adopt(&dashboard, &alex()).await.unwrap(), 0);
    let texts: Vec<String> = memory
        .list(&alex())
        .await
        .unwrap()
        .into_iter()
        .map(|f| f.text)
        .collect();
    assert_eq!(texts, ["Birthday on 12 May", "Allergic to nuts"]);
    assert!(memory.list(&dashboard).await.unwrap().is_empty());
    let profile = memory.profile(&alex()).await.unwrap();
    assert_eq!(profile.home_city.as_deref(), Some("Kazan"));
    assert!(memory.profile(&dashboard).await.unwrap().is_empty());
}
