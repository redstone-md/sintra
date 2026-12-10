//! The memory tools and the weather's home city, over the in-memory store.

use super::memory_tool::{MemoryKind, MemoryTool};
use crate::builtin::common::geo::Geocoder;
use crate::builtin::common::http::Http;
use crate::builtin::weather::{WeatherKind, WeatherTool};
use crate::domain::tool::{Tool, ToolContext};
use serde_json::json;
use sintra_config::{ConfigStore, MemoryConfig, PersonaConfig};
use sintra_identity::{Assurance, Principal};
use sintra_memory::{InMemoryStore, MemoryService};
use sintra_shared::{Locale, PrincipalId};
use std::sync::Arc;

fn ctx(id: &str) -> ToolContext {
    ToolContext {
        principal: Principal {
            id: PrincipalId::new(id),
            roles: Vec::new(),
            locale: Locale::Ru,
        },
        assurance: Assurance::Account,
        audience: 1,
        origin: None,
        conversation: None,
    }
}

fn memory() -> Arc<MemoryService> {
    let settings = Arc::new((MemoryConfig::default(), PersonaConfig::default()));
    Arc::new(MemoryService::new(Arc::new(InMemoryStore::new()), settings))
}

#[tokio::test]
async fn each_person_reaches_only_their_own_memory() {
    let memory = memory();
    let remember = MemoryTool::new(MemoryKind::Remember, memory.clone());
    let list = MemoryTool::new(MemoryKind::List, memory.clone());
    let forget = MemoryTool::new(MemoryKind::Forget, memory.clone());
    remember
        .call(&ctx("alex"), json!({"text": "Аллергия на орехи"}))
        .await
        .unwrap();
    let theirs = list.call(&ctx("sam"), json!({})).await.unwrap().content;
    assert!(!theirs.contains("орехи"), "{theirs}");
    assert!(
        forget
            .call(&ctx("sam"), json!({"number": 1}))
            .await
            .is_err()
    );
    let own = list.call(&ctx("alex"), json!({})).await.unwrap().content;
    assert!(own.contains("1. Аллергия на орехи"), "{own}");
}

#[tokio::test]
async fn weather_defaults_to_the_askers_home_city() {
    // reqwest is built without a crypto provider; the binary installs ring.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sintra.toml");
    let example = include_str!("../../../../../configs/sintra.example.toml").replace(
        "# default_location = \"Moscow\"",
        "default_location = \"Moscow\"",
    );
    std::fs::write(&path, example).unwrap();
    let config = Arc::new(ConfigStore::load(&path).unwrap());
    let memory = memory();
    let remember = MemoryTool::new(MemoryKind::Remember, memory.clone());
    remember
        .call(&ctx("alex"), json!({"text": "Казань", "key": "home_city"}))
        .await
        .unwrap();
    let http = Http::new().unwrap();
    let weather = WeatherTool::new(
        WeatherKind::Now,
        http.clone(),
        Arc::new(Geocoder::new(http)),
        config,
        Some(memory),
    );
    let asked = json!({"location": "Paris"});
    assert_eq!(
        weather.location(&ctx("alex"), &asked).await.unwrap(),
        "Paris"
    );
    let none = json!({});
    assert_eq!(
        weather.location(&ctx("alex"), &none).await.unwrap(),
        "Казань"
    );
    assert_eq!(
        weather.location(&ctx("sam"), &none).await.unwrap(),
        "Moscow"
    );
}
