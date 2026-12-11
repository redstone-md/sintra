//! `/users`: people and role rules saved to `acl.toml`.

use super::Fixture;
use axum::http::{Method, StatusCode};
use serde_json::json;

#[tokio::test]
async fn the_first_save_creates_acl_toml_and_roles_show_their_tools() {
    let fixture = Fixture::new();
    let owner =
        json!({ "id": "alex", "name": "Alex", "roles": ["owner"], "accounts": ["telegram:1"] });
    let (status, body) = fixture
        .call(Method::POST, "/api/v1/users/people", Some(owner))
        .await;
    assert_eq!(status, StatusCode::CREATED, "{body}");
    assert_eq!(body["exists"], true);
    assert_eq!(body["people"][0]["name"], "Alex");

    let bad_zone = json!({ "id": "sam", "timezone": "Mars/Base" });
    let (status, _) = fixture
        .call(Method::POST, "/api/v1/users/people", Some(bad_zone))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);

    let (status, body) = fixture
        .call(Method::DELETE, "/api/v1/users/people/alex", None)
        .await;
    assert_eq!(status, StatusCode::CONFLICT, "{body}");

    let (status, body) = fixture.call(Method::GET, "/api/v1/users/roles", None).await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["roles"][0]["name"], "owner");
    assert_eq!(body["roles"][0]["access"][0]["decision"], "allow");
}
