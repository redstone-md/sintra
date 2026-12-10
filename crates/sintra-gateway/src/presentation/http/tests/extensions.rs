//! `/mcp` and `/skills`.

use super::Fixture;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn an_mcp_server_is_saved_shown_without_secrets_and_removed() {
    let fixture = Fixture::new();
    let entry = json!({
        "name": "docs",
        "url": "https://mcp.example.com/mcp",
        "headers": {"Authorization": "Bearer ${DOCS_MCP_TOKEN}"},
        "deferred": true
    });
    let (status, body) = fixture
        .call(Method::PUT, "/api/v1/mcp/servers/docs", Some(entry))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    let server = &body["servers"][0];
    assert_eq!(
        server["config"]["headers"]["Authorization"],
        "Bearer ${DOCS_MCP_TOKEN}"
    );
    assert_eq!(
        server["secrets"],
        json!([{"name": "DOCS_MCP_TOKEN", "source": null}])
    );
    assert_eq!(server["status"]["state"], "idle");
    let saved = std::fs::read_to_string(fixture.dir.path().join("sintra.toml")).unwrap();
    assert!(saved.contains("[[mcp.servers]]"), "{saved}");

    let (_, status_body) = fixture.call(Method::GET, "/api/v1/status", None).await;
    assert_eq!(status_body["mcp"][0]["name"], "docs");

    let bad = json!({"name": "docs", "command": "x", "env": {"K": "${SINTRA_GATEWAY_TOKEN}"}});
    let (status, _) = fixture
        .call(Method::PUT, "/api/v1/mcp/servers/docs", Some(bad))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, _) = fixture
        .call(Method::DELETE, "/api/v1/mcp/servers/docs", None)
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (status, _) = fixture
        .call(Method::DELETE, "/api/v1/mcp/servers/docs", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn builtin_skills_are_listed_and_cannot_be_removed() {
    let fixture = Fixture::new();
    let (status, body) = fixture.call(Method::GET, "/api/v1/skills", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body[0]["name"], "skill-creator");
    assert_eq!(body[0]["tier"], "builtin");
    let (status, _) = fixture
        .call(Method::DELETE, "/api/v1/skills/skill-creator", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}
