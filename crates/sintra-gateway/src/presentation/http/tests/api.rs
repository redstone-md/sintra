//! Status, config, secrets, catalogue and parsing.

use super::{Fixture, as_input};
use axum::body::Body;
use axum::http::{Method, Request, StatusCode};
use serde_json::{Value, json};
use tower::ServiceExt;

#[tokio::test]
async fn api_without_token_is_unauthorized() {
    let fixture = Fixture::new();
    let request = Request::get("/api/v1/status").body(Body::empty()).unwrap();
    let response = fixture.gateway.router().oneshot(request).await.unwrap();
    assert_eq!(response.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn parse_returns_the_play_intent() {
    let fixture = Fixture::new();
    let (status, body) = fixture
        .call(
            Method::POST,
            "/api/v1/parse",
            Some(json!({ "phrase": "Синтра, включи джаз" })),
        )
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body["fast_intent"],
        json!({ "Play": { "text": "джаз", "source": null } })
    );
    let long = json!({ "phrase": "а".repeat(501) });
    let (status, _) = fixture
        .call(Method::POST, "/api/v1/parse", Some(long))
        .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_saved_config_applies_to_status_and_parsing() {
    let fixture = Fixture::new();
    let (_, view) = fixture.call(Method::GET, "/api/v1/config", None).await;
    let mut input = as_input(view);
    input["profile"] = json!("desktop");
    input["voice"]["names"] = json!(["алиса"]);
    input["channels"]["telegram"]["enabled"] = json!(true);
    let (status, saved) = fixture
        .call(Method::PUT, "/api/v1/config", Some(input))
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["channels"]["telegram"]["enabled"], true);

    let (_, status_body) = fixture.call(Method::GET, "/api/v1/status", None).await;
    assert_eq!(status_body["profile"], "desktop");
    assert!(status_body["channels"].is_array(), "{status_body}");
    let phrase = Some(json!({ "phrase": "Алиса, стоп" }));
    let (_, parsed) = fixture.call(Method::POST, "/api/v1/parse", phrase).await;
    assert_eq!(parsed["addressed"], true);
}

#[tokio::test]
async fn an_invalid_config_is_rejected_with_the_reason() {
    let fixture = Fixture::new();
    let (_, view) = fixture.call(Method::GET, "/api/v1/config", None).await;
    let mut input = as_input(view);
    input["llm"]["providers"][0]["model"] = json!("");
    let (status, body) = fixture
        .call(Method::PUT, "/api/v1/config", Some(input))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
    assert!(body["error"].as_str().unwrap().contains("model is empty"));
}

#[tokio::test]
async fn a_stored_key_shows_as_file_without_its_value() {
    let fixture = Fixture::new();
    let uri = "/api/v1/secrets/GROQ_API_KEY";
    let (status, _) = fixture
        .call(Method::PUT, uri, Some(json!({ "value": "gsk_test" })))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT);
    let (_, view) = fixture.call(Method::GET, "/api/v1/config", None).await;
    let groq = &view["llm"]["providers"][2];
    assert_eq!(groq["key_source"], "file");
    assert!(!view.to_string().contains("gsk_test"));

    let bad = fixture
        .call(
            Method::PUT,
            "/api/v1/secrets/bad-name",
            Some(json!({ "value": "x" })),
        )
        .await;
    assert_eq!(bad.0, StatusCode::BAD_REQUEST);
    let (status, _) = fixture.call(Method::DELETE, uri, None).await;
    assert_eq!(status, StatusCode::NO_CONTENT);

    let bot = "/api/v1/secrets/TELEGRAM_BOT_TOKEN";
    let (status, _) = fixture
        .call(Method::PUT, bot, Some(json!({ "value": "123:abc" })))
        .await;
    assert_eq!(
        status,
        StatusCode::NO_CONTENT,
        "channel tokens are stored too"
    );
    let (_, view) = fixture.call(Method::GET, "/api/v1/config", None).await;
    let telegram = &view["channels"]["telegram"];
    assert_eq!(telegram["token_name"], "TELEGRAM_BOT_TOKEN");
    assert_eq!(telegram["token_source"], "file");
    assert!(!view.to_string().contains("123:abc"));

    let brave = "/api/v1/secrets/BRAVE_API_KEY";
    let (status, _) = fixture
        .call(Method::PUT, brave, Some(json!({ "value": "brave-secret" })))
        .await;
    assert_eq!(status, StatusCode::NO_CONTENT, "search keys are stored too");
    let (_, view) = fixture.call(Method::GET, "/api/v1/config", None).await;
    assert_eq!(view["tools"]["key_sources"]["BRAVE_API_KEY"], "file");
    assert_eq!(view["tools"]["key_sources"]["TAVILY_API_KEY"], Value::Null);
    assert!(!view.to_string().contains("brave-secret"));
}

#[tokio::test]
async fn tool_settings_round_trip_and_search_keys_stay_with_search() {
    let fixture = Fixture::new();
    let (_, view) = fixture.call(Method::GET, "/api/v1/config", None).await;
    let mut input = as_input(view);
    input["tools"]["groups"] = json!(["web", "calc"]);
    input["tools"]["weather"]["default_location"] = json!("Москва");
    let (status, saved) = fixture
        .call(Method::PUT, "/api/v1/config", Some(input.clone()))
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");
    assert_eq!(saved["tools"]["groups"], json!(["web", "calc"]));
    assert_eq!(saved["tools"]["weather"]["default_location"], "Москва");

    input["llm"]["providers"][0]["api_key_env"] = json!("BRAVE_API_KEY");
    let (status, _) = fixture
        .call(Method::PUT, "/api/v1/config", Some(input))
        .await;
    assert_eq!(status, StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn catalog_lists_presets_and_reports_an_outage() {
    let fixture = Fixture::new();
    let (_, body) = fixture
        .call(Method::GET, "/api/v1/catalog/presets", None)
        .await;
    assert!(
        body["presets"]
            .as_array()
            .unwrap()
            .iter()
            .any(|p| p["id"] == "groq")
    );
    let models = "/api/v1/catalog/presets/groq/models";
    assert_eq!(
        fixture.call(Method::GET, models, None).await.0,
        StatusCode::BAD_GATEWAY
    );
    let missing = "/api/v1/catalog/presets/nope/models";
    assert_eq!(
        fixture.call(Method::GET, missing, None).await.0,
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn the_schedule_lists_jobs_and_refuses_unknown_ones() {
    let fixture = Fixture::new();
    let (status, body) = fixture.call(Method::GET, "/api/v1/schedule", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "enabled": true, "jobs": [] }));
    let (status, _) = fixture
        .call(Method::DELETE, "/api/v1/schedule/42", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, body) = fixture.call(Method::GET, "/api/v1/watches", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body, json!({ "enabled": true, "watches": [] }));
    let (status, _) = fixture
        .call(Method::DELETE, "/api/v1/watches/7", None)
        .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn the_browser_page_reports_a_disabled_browser() {
    let fixture = Fixture::new();
    let (status, body) = fixture.call(Method::GET, "/api/v1/browser", None).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["enabled"], json!(false));
    let open = json!({ "url": "https://example.org" });
    let (status, _) = fixture
        .call(Method::POST, "/api/v1/browser/tabs", Some(open))
        .await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
}
