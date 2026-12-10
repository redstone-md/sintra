//! Chat and provider tests against a local OpenAI-compatible mock.

use super::Fixture;
use axum::Json;
use axum::extract::State;
use axum::http::{Method, StatusCode};
use axum::routing::post;
use serde_json::{Value, json};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Serves `/v1/chat/completions`: first a `time.now` call, then text.
async fn mock_llm() -> String {
    async fn complete(
        State(calls): State<Arc<AtomicUsize>>,
        Json(body): Json<Value>,
    ) -> Json<Value> {
        let call = calls.fetch_add(1, Ordering::SeqCst);
        let has_tool_result = body["messages"]
            .as_array()
            .is_some_and(|m| m.iter().any(|m| m["role"] == "tool"));
        let message = if call == 0 && !has_tool_result {
            json!({"role": "assistant", "content": null, "tool_calls": [{
                "id": "c1", "type": "function",
                "function": {"name": "time__now", "arguments": "{}"}}]})
        } else {
            json!({"role": "assistant", "content": "Сейчас день."})
        };
        Json(json!({
            "model": "mock-1",
            "choices": [{"message": message}],
            "usage": {"prompt_tokens": 7, "completion_tokens": 2}
        }))
    }
    let app = axum::Router::new()
        .route("/v1/chat/completions", post(complete))
        .with_state(Arc::new(AtomicUsize::new(0)));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await });
    format!("http://{addr}/v1")
}

fn config(base_url: &str) -> String {
    format!(
        "[[llm.providers]]\nname = \"mock\"\nkind = \"openai-compatible\"\n\
         base_url = \"{base_url}\"\nmodel = \"mock-1\"\n"
    )
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chat_turn_runs_a_tool_and_keeps_the_session() {
    let fixture = Fixture::with_config(&config(&mock_llm().await));
    let first = json!({ "message": "Который час?" });
    let (status, body) = fixture
        .call(Method::POST, "/api/v1/chat", Some(first))
        .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["reply"], "Сейчас день.");
    assert_eq!(body["provider"], "mock");
    assert_eq!(body["steps"][0]["tool"], "time.now");
    assert_eq!(body["steps"][0]["status"], "ok");
    assert_eq!(body["usage"]["input_tokens"], 14);

    let next = json!({ "session": body["session"], "message": "Спасибо" });
    let (status, again) = fixture.call(Method::POST, "/api/v1/chat", Some(next)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(again["session"], body["session"]);
    let context = json!({ "session": body["session"], "message": "/context" });
    let (status, report) = fixture
        .call(Method::POST, "/api/v1/chat", Some(context))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert!(
        report["reply"].as_str().unwrap().contains("messages: 6"),
        "{report}"
    );
    assert_eq!(report["provider"], "", "answered without the model");
    let empty = Some(json!({ "message": "  " }));
    assert_eq!(
        fixture.call(Method::POST, "/api/v1/chat", empty).await.0,
        StatusCode::BAD_REQUEST
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_chain_with_no_usable_provider_is_unavailable() {
    let fixture = Fixture::new();
    let message = Some(json!({ "message": "hi" }));
    let (status, body) = fixture.call(Method::POST, "/api/v1/chat", message).await;
    assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE);
    assert!(
        body["error"].as_str().unwrap().contains("is not set"),
        "{body}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_provider_test_reports_the_reply_or_the_missing_key() {
    let base_url = mock_llm().await;
    let fixture = Fixture::with_config(&config(&base_url));
    let provider = json!({ "name": "mock", "kind": "openai-compatible",
                           "base_url": base_url, "model": "mock-1" });
    let (_, ok) = fixture
        .call(Method::POST, "/api/v1/providers/test", Some(provider))
        .await;
    assert_eq!(ok["ok"], true, "{ok}");

    let keyed = json!({ "name": "x", "kind": "openai-compatible", "base_url": base_url,
                        "model": "m", "api_key_env": "TEST_UNSET_PROVIDER_KEY" });
    let (status, failed) = fixture
        .call(Method::POST, "/api/v1/providers/test", Some(keyed))
        .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(failed["error"]["kind"], "misconfigured");

    let stealing = json!({ "name": "x", "kind": "openai-compatible", "base_url": base_url,
                           "model": "m", "api_key_env": "SINTRA_GATEWAY_TOKEN" });
    let (status, _) = fixture
        .call(Method::POST, "/api/v1/providers/test", Some(stealing))
        .await;
    assert_eq!(
        status,
        StatusCode::UNPROCESSABLE_ENTITY,
        "Sintra's own secrets never leave"
    );
}
