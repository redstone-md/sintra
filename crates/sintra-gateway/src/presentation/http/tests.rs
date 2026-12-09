use crate::application::config_view::{ConfigService, EnvSecrets};
use crate::{Gateway, GatewayServices, GatewayToken, ParseService, StatusService, TokenAuth};
use axum::body::{Body, to_bytes};
use axum::http::{Request, StatusCode, header};
use serde_json::{Value, json};
use sintra_config::Config;
use std::sync::Arc;
use std::time::Instant;
use tower::ServiceExt;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";

fn gateway() -> Gateway {
    let config = Config::from_toml(include_str!("../../../../../configs/sintra.example.toml"))
        .expect("example config is valid");
    let services = GatewayServices {
        auth: TokenAuth::new(GatewayToken::new(TOKEN).expect("token is long enough")),
        status: StatusService::new("0.0.0-test", config.profile, Instant::now()),
        config: ConfigService::new(config, Arc::new(EnvSecrets)),
        parse: ParseService::default(),
    };
    Gateway::new(services, None)
}

async fn send(request: Request<Body>) -> (StatusCode, Value) {
    let response = gateway()
        .router()
        .oneshot(request)
        .await
        .expect("infallible");
    let status = response.status();
    let bytes = to_bytes(response.into_body(), usize::MAX)
        .await
        .expect("body");
    (status, serde_json::from_slice(&bytes).expect("JSON body"))
}

fn authorized(builder: axum::http::request::Builder) -> axum::http::request::Builder {
    builder.header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
}

fn parse_request(phrase: &str) -> Request<Body> {
    authorized(Request::post("/api/v1/parse"))
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(json!({ "phrase": phrase }).to_string()))
        .expect("request")
}

#[tokio::test]
async fn api_without_token_is_unauthorized() {
    let request = Request::get("/api/v1/status").body(Body::empty()).unwrap();
    let (status, body) = send(request).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);
    assert_eq!(body, json!({ "error": "unauthorized" }));
}

#[tokio::test]
async fn status_with_token_reports_the_profile() {
    let request = authorized(Request::get("/api/v1/status"))
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(request).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(body["name"], "sintra");
    assert_eq!(body["profile"], "pi4");
}

#[tokio::test]
async fn parse_returns_the_play_intent() {
    let (status, body) = send(parse_request("Синтра, включи джаз")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(
        body,
        json!({
            "addressed": true,
            "text": "включи джаз",
            "fast_intent": { "Play": { "text": "джаз", "source": null } },
        })
    );
}

#[tokio::test]
async fn oversized_phrase_is_rejected() {
    let (status, body) = send(parse_request(&"а".repeat(501))).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(body["error"].is_string());
}
