use crate::{
    CatalogService, ConfigService, Gateway, GatewayServices, GatewayToken, ParseService,
    SecretService, StatusService, TokenAuth,
};
use axum::body::{Body, to_bytes};
use axum::http::{Method, Request, StatusCode, header};
use serde_json::{Value, json};
use sintra_catalog::{CatalogError, ModelCatalog, ModelSource, ProviderModels};
use sintra_config::{ConfigStore, SecretStore};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tempfile::TempDir;
use tower::ServiceExt;

const TOKEN: &str = "0123456789abcdef0123456789abcdef";
const EXAMPLE: &str = include_str!("../../../../../configs/sintra.example.toml");

struct Offline;

#[async_trait::async_trait]
impl ModelSource for Offline {
    async fn fetch(&self, _: &[&str]) -> Result<ProviderModels, CatalogError> {
        Err(CatalogError::Unavailable("offline".into()))
    }
}

/// A gateway over a copy of the example config in a temporary directory.
struct Fixture {
    _dir: TempDir,
    gateway: Gateway,
}

impl Fixture {
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sintra.toml");
        std::fs::write(&path, EXAMPLE).unwrap();
        let store = Arc::new(ConfigStore::load(&path).unwrap());
        let secrets = Arc::new(SecretStore::load(&SecretStore::beside(&path)).unwrap());
        let catalog = ModelCatalog::new(Box::new(Offline), Duration::ZERO);
        let services = GatewayServices {
            auth: TokenAuth::new(GatewayToken::new(TOKEN).unwrap()),
            status: StatusService::new("0.0.0-test", store.clone(), Instant::now()),
            config: ConfigService::new(store.clone(), secrets.clone()),
            secrets: SecretService::new(secrets),
            catalog: CatalogService::new(catalog),
            parse: ParseService::new(store, ParseService::DEFAULT_MAX_CHARS),
        };
        Self {
            _dir: dir,
            gateway: Gateway::new(services, None),
        }
    }

    async fn call(&self, method: Method, uri: &str, body: Option<Value>) -> (StatusCode, Value) {
        let builder = Request::builder()
            .method(method)
            .uri(uri)
            .header(header::AUTHORIZATION, format!("Bearer {TOKEN}"))
            .header(header::CONTENT_TYPE, "application/json");
        let body = body.map_or_else(Body::empty, |b| Body::from(b.to_string()));
        let response = self
            .gateway
            .router()
            .oneshot(builder.body(body).unwrap())
            .await
            .unwrap();
        let status = response.status();
        let bytes = to_bytes(response.into_body(), usize::MAX).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        )
    }
}

/// The view without fields the PUT body does not take.
fn as_input(mut view: Value) -> Value {
    let object = view.as_object_mut().unwrap();
    object.remove("path");
    for provider in object["llm"]["providers"].as_array_mut().unwrap() {
        provider.as_object_mut().unwrap().remove("key_source");
    }
    view
}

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
    let (status, saved) = fixture
        .call(Method::PUT, "/api/v1/config", Some(input))
        .await;
    assert_eq!(status, StatusCode::OK, "{saved}");

    let (_, status_body) = fixture.call(Method::GET, "/api/v1/status", None).await;
    assert_eq!(status_body["profile"], "desktop");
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
