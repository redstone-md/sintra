//! The memory tables against a temporary file.

use crate::SqliteHistory;
use sintra_memory::{FactSource, MemoryStore, NewFact, Profile, search_terms};
use sintra_shared::PrincipalId;

#[tokio::test]
async fn facts_are_found_by_inflected_words_and_stay_with_their_owner() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(SqliteHistory::FILE_NAME);
    let memory = SqliteHistory::open(&path, 8, 40).unwrap().memory();
    let (alex, sam) = (PrincipalId::new("alex"), PrincipalId::new("sam"));
    let fact = |text: &str| NewFact::new(text, None, FactSource::Explicit).unwrap();
    memory
        .insert(&alex, &fact("Любит зелёный чай"))
        .await
        .unwrap();
    let sister = memory
        .insert(&alex, &fact("Сестра живёт в Казани"))
        .await
        .unwrap();
    memory
        .insert(&sam, &fact("Сестра живёт в Казани"))
        .await
        .unwrap();

    let found = memory
        .search(&alex, &search_terms("погода у сестры в Казань"), 5)
        .await
        .unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].id, sister.id);
    let tea = memory
        .search(&alex, &search_terms("зеленый чаек"), 5)
        .await
        .unwrap();
    assert_eq!(tea[0].text, "Любит зелёный чай");

    // Another person's id never reaches alex's fact.
    assert!(!memory.remove(&sam, sister.id).await.unwrap());
    assert!(
        memory
            .update(&sam, sister.id, &fact("x"))
            .await
            .unwrap()
            .is_none()
    );
    assert!(memory.remove(&alex, sister.id).await.unwrap());
    assert!(
        memory
            .search(&alex, &search_terms("Казань"), 5)
            .await
            .unwrap()
            .is_empty()
    );

    let profile = Profile {
        home_city: Some("Kazan".into()),
        ..Profile::default()
    };
    memory.save_profile(&alex, &profile).await.unwrap();
    assert_eq!(memory.profile(&alex).await.unwrap(), profile);
    assert_eq!(memory.profile(&sam).await.unwrap(), Profile::default());
    let people = memory.people().await.unwrap();
    assert_eq!(people.len(), 2);
    assert!(people[0].has_profile && people[0].facts == 1);
}
