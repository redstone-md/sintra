//! `/memory`: editing a person's profile and facts from the dashboard.

use super::Fixture;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn the_owner_edits_a_profile_and_forgets_a_fact() {
    let fixture = Fixture::new();
    let (status, body) = fixture
        .call(
            Method::PUT,
            "/api/v1/memory/people/alex/profile",
            Some(json!({ "home_city": "Казань", "address": "informal", "length": "short" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["home_city"], "Казань");
    let (status, _) = fixture
        .call(
            Method::PUT,
            "/api/v1/memory/people/alex/profile",
            Some(json!({ "timezone": "Mars/Base" })),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let fact = json!({ "text": "Аллергия на орехи" });
    let (status, body) = fixture
        .call(Method::POST, "/api/v1/memory/people/alex/facts", Some(fact))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let id = body["facts"][0]["id"].as_i64().unwrap();
    let password = json!({ "text": "пароль от почты hunter2" });
    let (status, _) = fixture
        .call(
            Method::POST,
            "/api/v1/memory/people/alex/facts",
            Some(password),
        )
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (_, people) = fixture
        .call(Method::GET, "/api/v1/memory/people", None)
        .await;
    assert_eq!(people["people"][0]["id"], "alex");
    assert_eq!(people["people"][0]["facts"], 1);
    let uri = format!("/api/v1/memory/people/alex/facts/{id}");
    let (status, _) = fixture.call(Method::DELETE, &uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, person) = fixture
        .call(Method::GET, "/api/v1/memory/people/alex", None)
        .await;
    assert_eq!(person["facts"], json!([]));
    assert_eq!(person["profile"]["length"], "short");
}

#[tokio::test]
async fn the_dashboard_chat_reads_the_acl_owners_memory() {
    let fixture = Fixture::new();
    let fact = json!({ "text": "Живёт в Казани" });
    let (status, _) = fixture
        .call(Method::POST, "/api/v1/memory/people/alex/facts", Some(fact))
        .await;
    assert_eq!(status, StatusCode::OK);
    let command = json!({ "message": "/memory" });
    let (status, body) = fixture
        .call(Method::POST, "/api/v1/chat", Some(command))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert!(
        body["reply"].as_str().unwrap().contains("Живёт в Казани"),
        "the dashboard acts as alex, not as a separate principal: {body}"
    );
}
