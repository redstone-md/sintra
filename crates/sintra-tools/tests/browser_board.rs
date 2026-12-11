//! A chessground-like board driven through the browser tools on each
//! engine: the snapshot points at the board layer, `browser.inspect` gives
//! its box, and pieces move only by pointer input, by a drag or by a press
//! on the piece and then on the destination. An engine whose browser is not
//! installed is skipped.

use regex::Regex;
use serde_json::{Value, json};
use sintra_browser::{BrowserEngine, BrowserService, BrowserSettings, browser_installed};
use sintra_config::BrowserConfig;
use sintra_identity::{Acl, AclPolicy, Assurance, ToolGate};
use sintra_shared::Locale;
use sintra_tools::{PublicAddressGuard, ToolContext, ToolRegistry, register_browser};

const BOARD: &str = include_str!("../../sintra-browser/tests/fixtures/chess.html");
const ACL: &str = "[[people]]\nid = \"alex\"\nroles = [\"owner\"]\n\n[[rules]]\nroles = [\"owner\"]\nallow = [\"*\"]\n";
/// Squares on the 8x8 board.
const SQUARES: f64 = 8.0;

async fn call(tools: &ToolRegistry, ctx: &ToolContext, name: &str, args: Value) -> String {
    let tool = tools.get(name).unwrap();
    match tool.call(ctx, args).await {
        Ok(output) => output.content,
        Err(error) => panic!("{name}: {error}"),
    }
}

/// A square's centre as a fraction of the board, white at the bottom.
fn fraction(square: &str) -> (f64, f64) {
    let bytes = square.as_bytes();
    let file = f64::from(bytes[0] - b'a');
    let rank = f64::from(bytes[1] - b'0');
    ((file + 0.5) / SQUARES, (SQUARES - rank + 0.5) / SQUARES)
}

/// The square on `board` as `browser.click` and `browser.drag` take it.
fn on_board(square: &str) -> Value {
    let (fx, fy) = fraction(square);
    json!({ "selector": "cg-board", "fx": fx, "fy": fy })
}

#[tokio::test(flavor = "multi_thread")]
async fn pieces_move_by_pointer_on_chrome() {
    play(BrowserEngine::Chrome).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn pieces_move_by_pointer_on_firefox() {
    play(BrowserEngine::Firefox).await;
}

async fn play(engine: BrowserEngine) {
    let config = BrowserConfig {
        enabled: true,
        engine,
        sandbox: false,
        allowed_hosts: vec!["127.0.0.1".into()],
        ..BrowserConfig::default()
    };
    if !browser_installed(&config) {
        eprintln!("skipped: no {} found", engine.as_str());
        return;
    }
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let dir = tempfile::tempdir().unwrap();
    let browser = BrowserService::new(
        BrowserSettings::new(config, dir.path()),
        std::sync::Arc::new(PublicAddressGuard),
    );
    let acl = Acl::from_toml(ACL).unwrap();
    let mut tools = ToolRegistry::new(ToolGate::new(AclPolicy::from_toml(ACL).unwrap()));
    register_browser(&mut tools, browser.clone());
    let ctx = ToolContext {
        principal: acl.directory.owner_principal("alex", Locale::En),
        assurance: Assurance::Account,
        audience: 1,
        origin: None,
        conversation: Some("discord:1".into()),
    };

    let page = call(
        &tools,
        &ctx,
        "browser.open",
        json!({ "url": serve().await }),
    )
    .await;
    assert!(page.contains("{layer cg-board.orient-white at "), "{page}");

    let boxes = call(
        &tools,
        &ctx,
        "browser.inspect",
        json!({ "selector": "cg-board" }),
    )
    .await;
    assert!(boxes.contains("piece.white.pawn box="), "{boxes}");
    let board = Regex::new(r"cg-board\.orient-white box=(\d+),(\d+) (\d+)x(\d+)")
        .unwrap()
        .captures(&boxes)
        .unwrap_or_else(|| panic!("no board box: {boxes}"));
    let n = |i: usize| board[i].parse::<f64>().unwrap();
    let (left, top, size) = (n(1), n(2), n(3));
    assert_eq!(size, 480.0, "{boxes}");

    let dragged = call(
        &tools,
        &ctx,
        "browser.drag",
        json!({ "from": on_board("e2"), "to": on_board("e4") }),
    )
    .await;
    assert!(dragged.contains("Moves: e2e4"), "{dragged}");

    call(&tools, &ctx, "browser.click", on_board("d2")).await;
    let clicked = call(&tools, &ctx, "browser.click", on_board("d7")).await;
    assert!(clicked.contains("Moves: e2e4 d2d7"), "{clicked}");
    assert!(clicked.contains("Clicks: "), "{clicked}");

    let (fx, fy) = fraction("h2");
    let (tx, ty) = fraction("h4");
    let at = |fx: f64, fy: f64| json!({ "x": left + fx * size, "y": top + fy * size });
    let viewport = call(
        &tools,
        &ctx,
        "browser.drag",
        json!({ "from": at(fx, fy), "to": at(tx, ty), "steps": 5 }),
    )
    .await;
    assert!(viewport.contains("Moves: e2e4 d2d7 h2h4"), "{viewport}");
    browser.shutdown().await;
}

async fn serve() -> String {
    let app = axum::Router::new().route(
        "/",
        axum::routing::get(|| async { axum::response::Html(BOARD) }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}/")
}
