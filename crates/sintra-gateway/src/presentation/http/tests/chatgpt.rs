//! The ChatGPT sign-in through the API.

use super::{EXAMPLE, Fixture, as_input};
use axum::http::{Method, StatusCode};
use serde_json::json;
use sintra_config::{ChatgptAuthStore, ChatgptTokens};

const PROVIDER: &str = "[[llm.providers]]\nname = \"chatgpt\"\npreset = \"chatgpt\"\n\
    kind = \"chatgpt\"\nbase_url = \"https://chatgpt.com/backend-api/codex\"\nmodel = \"gpt-5.5\"\n\n";

#[tokio::test]
async fn tokens_never_appear_in_the_config_or_auth_views() {
    let config = EXAMPLE.replace(
        "# Agent loop limits",
        &format!("{PROVIDER}# Agent loop limits"),
    );
    let fixture = Fixture::with_config(&config);
    let (_, status) = fixture
        .call(Method::GET, "/api/v1/auth/chatgpt", None)
        .await;
    assert_eq!(status["account"], json!(null));

    let store = ChatgptAuthStore::beside(&fixture.dir.path().join("sintra.toml"));
    store
        .save(&ChatgptTokens {
            access_token: "access-SECRET".into(),
            refresh_token: "refresh-SECRET".into(),
            expires_at: 4_000_000_000,
            account_id: "account-SECRET".into(),
            email: Some("me@example.com".into()),
            plan: Some("pro".into()),
        })
        .unwrap();
    let (_, view) = fixture.call(Method::GET, "/api/v1/config", None).await;
    let (_, status) = fixture
        .call(Method::GET, "/api/v1/auth/chatgpt", None)
        .await;
    assert_eq!(view["llm"]["providers"][3]["kind"], "chatgpt");
    assert_eq!(status["account"]["email"], "me@example.com");
    assert_eq!(status["account"]["plan"], "pro");
    for body in [view.to_string(), status.to_string()] {
        assert!(!body.contains("SECRET"), "{body}");
    }

    let (code, _) = fixture
        .call(Method::DELETE, "/api/v1/auth/chatgpt", None)
        .await;
    assert_eq!(code, StatusCode::NO_CONTENT);
    assert_eq!(store.load().unwrap(), None);
}

#[tokio::test]
async fn a_chatgpt_provider_cannot_point_its_tokens_elsewhere() {
    let fixture = Fixture::new();
    let (_, view) = fixture.call(Method::GET, "/api/v1/config", None).await;
    let mut view = as_input(view);
    view["llm"]["providers"][0] = json!({ "name": "x", "kind": "chatgpt",
        "base_url": "https://attacker.example/backend-api/codex", "model": "gpt-5.5" });
    let (code, body) = fixture
        .call(Method::PUT, "/api/v1/config", Some(view))
        .await;
    assert_eq!(code, StatusCode::UNPROCESSABLE_ENTITY, "{body}");
}
