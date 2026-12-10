//! Streaming against local mock servers in both wire formats.

use crate::domain::error::ProviderError;
use crate::domain::message::{Message, Role};
use crate::domain::provider::{CompletionRequest, KeyLookup, Provider};
use crate::infrastructure::http::HttpProvider;
use axum::Json;
use axum::body::Body;
use axum::extract::State;
use axum::http::{StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde_json::{Value, json};
use sintra_config::{ProviderConfig, ProviderKind};
use std::sync::{Arc, Mutex};
use std::time::Duration;

struct NoKeys;

impl KeyLookup for NoKeys {
    fn key(&self, _: &str) -> Option<String> {
        None
    }
}

/// What the mock answers to a request that asks for a stream.
#[derive(Clone)]
enum Mode {
    Sse(&'static str),
    /// One event, then silence.
    Stall(&'static str),
    /// 400 for a stream, a whole JSON answer otherwise.
    RefuseStream,
}

type Bodies = Arc<Mutex<Vec<Value>>>;

async fn serve(mode: Mode) -> (String, Bodies) {
    async fn handle(
        State((mode, bodies)): State<(Mode, Bodies)>,
        Json(body): Json<Value>,
    ) -> Response {
        let streamed = body["stream"] == true;
        bodies.lock().unwrap().push(body);
        let sse =
            |body: Body| ([(header::CONTENT_TYPE, "text/event-stream")], body).into_response();
        match (mode, streamed) {
            (Mode::Sse(text), _) => sse(Body::from(text)),
            (Mode::Stall(first), _) => {
                let first = futures_util::stream::once(async move {
                    Ok::<_, std::io::Error>(first.as_bytes().to_vec())
                });
                sse(Body::from_stream(futures_util::StreamExt::chain(
                    first,
                    futures_util::stream::pending(),
                )))
            }
            (Mode::RefuseStream, true) => (
                StatusCode::BAD_REQUEST,
                Json(json!({"error": {"message": "stream is not supported"}})),
            )
                .into_response(),
            (Mode::RefuseStream, false) => Json(json!({
                "model": "m",
                "choices": [{"message": {"content": "whole"}}]
            }))
            .into_response(),
        }
    }
    let bodies = Bodies::default();
    let app = axum::Router::new()
        .route("/v1/chat/completions", post(handle))
        .route("/v1/messages", post(handle))
        .with_state((mode, bodies.clone()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await });
    (format!("http://{addr}/v1"), bodies)
}

fn provider(kind: ProviderKind, base_url: String) -> HttpProvider {
    // Deprecated for lacking post-quantum key exchange, which ADR 0006 accepts.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let config = ProviderConfig {
        name: "mock".into(),
        preset: None,
        kind,
        base_url,
        model: "m".into(),
        api_key_env: None,
        context_window: None,
    };
    HttpProvider::new(config, Arc::new(NoKeys), reqwest::Client::new())
}

fn request() -> CompletionRequest {
    CompletionRequest {
        messages: vec![
            Message::text(Role::System, "Be brief."),
            Message::text(Role::User, "hi"),
        ],
        cache_key: Some("sintra".into()),
        ..CompletionRequest::default()
    }
}

async fn stream(
    provider: &HttpProvider,
) -> (Result<crate::Completion, ProviderError>, Vec<String>) {
    let deltas = Mutex::new(Vec::new());
    let sink = |text: &str| deltas.lock().unwrap().push(text.to_owned());
    let result = provider.stream(&request(), &sink).await;
    (result, deltas.into_inner().unwrap())
}

const OPENAI: &str = "\
data: {\"model\":\"m-1\",\"choices\":[{\"delta\":{\"content\":\"Hel\"}}]}\n\n\
data: {\"choices\":[{\"delta\":{\"content\":\"lo\",\"tool_calls\":[{\"index\":0,\"id\":\"c1\",\
\"function\":{\"name\":\"time__now\",\"arguments\":\"{\\\"tz\\\":\"}}]}}]}\n\n\
data: {\"choices\":[{\"delta\":{\"tool_calls\":[{\"index\":0,\"function\":{\"arguments\":\"\\\"UTC\\\"}\"}}]},\
\"finish_reason\":\"tool_calls\"}]}\n\n\
data: {\"choices\":[],\"usage\":{\"prompt_tokens\":9,\"completion_tokens\":4}}\n\n\
data: [DONE]\n\n";

#[tokio::test]
async fn openai_stream_delivers_text_tool_calls_and_usage() {
    let (url, bodies) = serve(Mode::Sse(OPENAI)).await;
    let (result, deltas) = stream(&provider(ProviderKind::OpenaiCompatible, url)).await;
    let completion = result.unwrap();
    assert_eq!(deltas, ["Hel", "lo"]);
    assert_eq!(completion.text, "Hello");
    assert_eq!(completion.model, "m-1");
    assert_eq!(completion.tool_calls[0].name, "time.now");
    assert_eq!(completion.tool_calls[0].arguments, json!({"tz": "UTC"}));
    assert_eq!(completion.usage.unwrap().input_tokens, 9);
    let body = &bodies.lock().unwrap()[0];
    assert_eq!(body["stream_options"]["include_usage"], true);
    assert!(
        body.get("prompt_cache_key").is_none(),
        "only api.openai.com gets it"
    );
}

const ANTHROPIC: &str = "\
event: message_start\ndata: {\"type\":\"message_start\",\"message\":{\"model\":\"claude\",\"usage\":{\"input_tokens\":12}}}\n\n\
event: ping\ndata: {\"type\":\"ping\"}\n\n\
event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":0,\"content_block\":{\"type\":\"text\",\"text\":\"\"}}\n\n\
event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":0,\"delta\":{\"type\":\"text_delta\",\"text\":\"Hi\"}}\n\n\
event: content_block_start\ndata: {\"type\":\"content_block_start\",\"index\":1,\"content_block\":{\"type\":\"tool_use\",\"id\":\"t1\",\"name\":\"time__now\",\"input\":{}}}\n\n\
event: content_block_delta\ndata: {\"type\":\"content_block_delta\",\"index\":1,\"delta\":{\"type\":\"input_json_delta\",\"partial_json\":\"{\\\"tz\\\": \\\"UTC\\\"}\"}}\n\n\
event: message_delta\ndata: {\"type\":\"message_delta\",\"delta\":{\"stop_reason\":\"tool_use\"},\"usage\":{\"output_tokens\":5}}\n\n\
event: message_stop\ndata: {\"type\":\"message_stop\"}\n\n";

#[tokio::test]
async fn anthropic_stream_delivers_text_tool_calls_and_caches_the_system_block() {
    let (url, bodies) = serve(Mode::Sse(ANTHROPIC)).await;
    let (result, deltas) = stream(&provider(ProviderKind::Anthropic, url)).await;
    let completion = result.unwrap();
    assert_eq!(deltas, ["Hi"]);
    assert_eq!(completion.tool_calls[0].id, "t1");
    assert_eq!(completion.tool_calls[0].arguments, json!({"tz": "UTC"}));
    let usage = completion.usage.unwrap();
    assert_eq!((usage.input_tokens, usage.output_tokens), (12, 5));
    let body = &bodies.lock().unwrap()[0];
    assert_eq!(body["stream"], true);
    assert_eq!(body["system"][0]["cache_control"]["type"], "ephemeral");
}

#[tokio::test]
async fn a_silent_stream_fails_after_the_idle_timeout() {
    let first = "data: {\"choices\":[{\"delta\":{\"content\":\"Hi\"}}]}\n\n";
    let (url, _) = serve(Mode::Stall(first)).await;
    let provider =
        provider(ProviderKind::OpenaiCompatible, url).with_idle_timeout(Duration::from_millis(200));
    let (result, deltas) = stream(&provider).await;
    assert_eq!(deltas, ["Hi"]);
    assert!(matches!(result, Err(ProviderError::Unavailable(m)) if m.contains("idle")));
}

#[tokio::test]
async fn a_provider_refusing_to_stream_answers_in_one_piece() {
    let (url, bodies) = serve(Mode::RefuseStream).await;
    let (result, deltas) = stream(&provider(ProviderKind::OpenaiCompatible, url)).await;
    assert_eq!(result.unwrap().text, "whole");
    assert_eq!(deltas, ["whole"]);
    assert_eq!(bodies.lock().unwrap().len(), 2);
}
