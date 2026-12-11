//! A local stand-in for lichess.org: fixed answers per path, the requests
//! it received, and a 401 for any request without the test token.

use axum::Router;
use axum::body::Body;
use axum::extract::{Request, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use sintra_config::{LichessConfig, SecretStore};
use sintra_identity::Directory;
use sintra_lichess::Lichess;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

pub const TOKEN: &str = "lip_test";

/// Answers by `METHOD path`, and the requests seen as `METHOD path body`.
#[derive(Clone, Default)]
pub struct Mock {
    answers: Arc<Mutex<HashMap<String, (StatusCode, String)>>>,
    pub seen: Arc<Mutex<Vec<String>>>,
}

impl Mock {
    pub fn answer(&self, route: &str, status: u16, body: &str) {
        self.answers.lock().unwrap().insert(
            route.to_owned(),
            (StatusCode::from_u16(status).unwrap(), body.to_owned()),
        );
    }

    pub fn seen(&self) -> Vec<String> {
        self.seen.lock().unwrap().clone()
    }

    /// Serves on a free port and returns the base address.
    pub async fn serve(&self) -> String {
        let app = Router::new().fallback(handle).with_state(self.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        format!("http://{address}")
    }
}

async fn handle(State(mock): State<Mock>, request: Request) -> Response {
    let authorized = bearer(request.headers()) == Some(format!("Bearer {TOKEN}"));
    let route = format!("{} {}", request.method(), request.uri());
    let body = axum::body::to_bytes(request.into_body(), 1 << 16)
        .await
        .unwrap_or_default();
    mock.seen.lock().unwrap().push(
        format!("{route} {}", String::from_utf8_lossy(&body))
            .trim()
            .to_owned(),
    );
    if !authorized {
        return StatusCode::UNAUTHORIZED.into_response();
    }
    let answer = mock.answers.lock().unwrap().get(&route).cloned();
    match answer {
        Some((status, body)) => (status, Body::from(body)).into_response(),
        None => (StatusCode::NOT_FOUND, "{\"error\":\"Not found\"}").into_response(),
    }
}

fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get("authorization")
        .and_then(|v| v.to_str().ok())
        .map(str::to_owned)
}

/// The service against `base` with the test token, `players` known.
pub fn lichess(base: &str, players: &[(&str, &str)], dir: &tempfile::TempDir) -> Arc<Lichess> {
    // Sintra installs the TLS provider at start; reqwest needs one.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let path = dir.path().join("sintra.secrets.toml");
    std::fs::write(&path, format!("LICHESS_TOKEN = \"{TOKEN}\"\n")).unwrap();
    let config = LichessConfig {
        enabled: true,
        base_url: base.to_owned(),
        players: players
            .iter()
            .map(|(name, person)| ((*name).to_owned(), (*person).to_owned()))
            .collect(),
        auto_accept: true,
        ..LichessConfig::default()
    };
    let secrets = Arc::new(SecretStore::load(&path).unwrap());
    Lichess::new(config, secrets, Directory::new()).unwrap()
}

pub const BOT: &str = r#"{"id":"sintrabot","username":"SintraBot","title":"BOT"}"#;

/// A game where SintraBot plays `color` after `moves`.
pub fn game_full(id: &str, bot_white: bool, moves: &str) -> String {
    let (bot, human) = (
        r#"{"id":"sintrabot","name":"SintraBot","title":"BOT","rating":1500}"#,
        r#"{"id":"alexchess","name":"AlexChess","rating":1620}"#,
    );
    let (white, black) = if bot_white {
        (bot, human)
    } else {
        (human, bot)
    };
    format!(
        r#"{{"type":"gameFull","id":"{id}","variant":{{"key":"standard"}},"speed":"blitz","rated":false,"white":{white},"black":{black},"initialFen":"startpos","clock":{{"initial":300000,"increment":2000}},"state":{{"type":"gameState","moves":"{moves}","wtime":300000,"btime":300000,"winc":2000,"binc":2000,"status":"started"}}}}"#
    ) + "\n"
}
