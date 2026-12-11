//! End to end without a model: the browser tools open a local board game,
//! read it and move; a watch on the tab then starts a turn when the other
//! player answers. Skips when the configured engine's browser, Chrome by
//! default, is not installed.

use async_trait::async_trait;
use jiff::{SignedDuration, Timestamp};
use serde_json::{Value, json};
use sintra_browser::{BrowserService, BrowserSettings, browser_installed};
use sintra_config::{BrowserConfig, ConfigStore};
use sintra_identity::{Acl, AclPolicy, Assurance, ToolGate};
use sintra_scheduler::{MemoryWatches, WatchRun, WatchRunner, WatchSettings, WatchTurns, Watcher};
use sintra_shared::{DomainError, Locale};
use sintra_tools::{
    PageReader, PublicAddressGuard, ToolContext, ToolRegistry, register_browser, register_watch,
};
use std::sync::{Arc, Mutex};
use std::time::Duration;

const GAME: &str = include_str!("../../sintra-browser/tests/fixtures/game.html");
const EXAMPLE: &str = include_str!("../../../configs/sintra.example.toml");
const ACL: &str = "[[people]]\nid = \"alex\"\nroles = [\"owner\"]\n\n[[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n";

/// The turns watches start, kept for the test to read.
#[derive(Default)]
struct Turns(Mutex<Vec<WatchRun>>);

#[async_trait]
impl WatchTurns for Turns {
    async fn start(&self, run: WatchRun) -> Result<(), DomainError> {
        self.0.lock().unwrap().push(run);
        Ok(())
    }
}

async fn call(tools: &ToolRegistry, ctx: &ToolContext, name: &str, args: Value) -> String {
    let tool = tools.get(name).unwrap();
    match tool.call(ctx, args).await {
        Ok(output) => output.content,
        Err(error) => panic!("{name}: {error}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_agent_moves_and_a_watch_hears_the_answer() {
    let config = BrowserConfig {
        enabled: true,
        sandbox: false,
        allowed_hosts: vec!["127.0.0.1".into()],
        ..BrowserConfig::default()
    };
    if !browser_installed(&config) {
        eprintln!("skipped: no {} found", config.engine.as_str());
        return;
    }
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("sintra.toml");
    std::fs::write(&path, EXAMPLE).unwrap();
    let store = Arc::new(ConfigStore::load(&path).unwrap());
    let browser = BrowserService::new(
        BrowserSettings::new(config, dir.path()),
        Arc::new(PublicAddressGuard),
    );
    let acl = Acl::from_toml(ACL).unwrap();
    let reader = PageReader::new(store)
        .unwrap()
        .with_browser(browser.clone());
    let watcher = Arc::new(Watcher::new(
        Arc::new(MemoryWatches::default()),
        Arc::new(reader),
        acl.directory.clone(),
        WatchSettings::default(),
    ));
    let mut tools = ToolRegistry::new(ToolGate::new(AclPolicy::from_toml(ACL).unwrap()));
    register_browser(&mut tools, browser.clone());
    register_watch(&mut tools, watcher.clone(), Some(browser.clone()));
    let ctx = ToolContext {
        principal: acl.directory.owner_principal("alex", Locale::En),
        assurance: Assurance::Account,
        audience: 1,
        origin: None,
        conversation: Some("discord:1".into()),
    };
    let url = serve_game().await;

    let page = call(&tools, &ctx, "browser.open", json!({ "url": url })).await;
    assert!(page.contains("[1] clickable \"Cell 1\""), "{page}");
    let watch = call(
        &tools,
        &ctx,
        "watch.create",
        json!({ "tab": "t1", "selector": ".cell", "label": "board", "instruction": "answer the move" }),
    )
    .await;
    assert!(watch.contains("Cell 1"), "the watch reads the tab: {watch}");

    let moved = call(&tools, &ctx, "browser.click", json!({ "ref": 1 })).await;
    assert!(moved.contains("\"X\""), "{moved}");
    tokio::time::sleep(Duration::from_millis(800)).await;
    let turns = Arc::new(Turns::default());
    let runner = WatchRunner::new(watcher, turns.clone());
    runner
        .tick(Timestamp::now() + SignedDuration::from_mins(1))
        .await;

    let runs = turns.0.lock().unwrap().clone();
    assert_eq!(runs.len(), 1, "the other player's move starts one turn");
    assert!(runs[0].note.contains("browser tab t1"), "{}", runs[0].note);
    assert!(runs[0].note.contains("X\nO"), "{}", runs[0].note);
    browser.shutdown().await;
}

async fn serve_game() -> String {
    let app = axum::Router::new().route(
        "/",
        axum::routing::get(|| async { axum::response::Html(GAME) }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}/")
}
