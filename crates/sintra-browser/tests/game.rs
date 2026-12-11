//! The browser against a local mini-game on each engine: open, read,
//! click, type, the navigation guard, tab ownership and a live-view frame.
//! An engine whose browser is not installed is skipped.

use async_trait::async_trait;
use sintra_browser::{
    BrowserEngine, BrowserError, BrowserService, BrowserSettings, Element, LiveInput,
    NavigationGuard, TabId, TabOwner, Target, WaitFor, browser_installed,
};
use sintra_config::BrowserConfig;
use std::sync::Arc;
use std::time::Duration;
use url::Url;

const GAME: &str = include_str!("fixtures/game.html");

/// Refuses everything the host rules leave to it, as a private-address
/// guard does for 10.0.0.1 and localhost.
struct RefuseAll;

#[async_trait]
impl NavigationGuard for RefuseAll {
    async fn check(&self, _: &Url) -> Result<(), String> {
        Err("private address".into())
    }
}

/// Serves the game. Its link points back at the same server as
/// `localhost`, which the host rules do not allow, so only the navigation
/// guard keeps the tab from following it.
async fn serve_game() -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let page = GAME.replace(
        "http://10.0.0.1/admin",
        &format!("http://localhost:{}/", address.port()),
    );
    let app = axum::Router::new().route(
        "/",
        axum::routing::get(|| async { axum::response::Html(page) }),
    );
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    format!("http://{address}/")
}

#[tokio::test(flavor = "multi_thread")]
async fn the_agent_plays_a_local_board_game_in_chrome() {
    play(BrowserEngine::Chrome).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn the_agent_plays_a_local_board_game_in_firefox() {
    play(BrowserEngine::Firefox).await;
}

async fn play(engine: BrowserEngine) {
    let config = BrowserConfig {
        enabled: true,
        engine,
        // Chrome refuses its sandbox as root, which CI containers are.
        sandbox: false,
        allowed_hosts: vec!["127.0.0.1".into()],
        ..BrowserConfig::default()
    };
    if !browser_installed(&config) {
        eprintln!("skipped: no {} found", engine.as_str());
        return;
    }
    // Sintra installs the TLS provider at start; geckodriver's HTTP client
    // needs one.
    #[allow(deprecated)]
    let _ = rustls::crypto::ring::default_provider().install_default();
    let profile = tempfile::tempdir().unwrap();
    let browser = BrowserService::new(
        BrowserSettings::new(config, profile.path()),
        Arc::new(RefuseAll),
    );
    let room = TabOwner::new("discord:1");
    let url = serve_game().await;

    let page = browser.open(&room, &url, false).await.unwrap();
    assert!(page.starts_with("Tab t1 · Tiny board"), "{page}");
    assert!(page.contains("[1] clickable \"Cell 1\""), "{page}");
    assert!(page.contains("Your move"), "{page}");

    let moved = browser
        .click(
            &room,
            None,
            &Target::On {
                element: Element::Ref(1),
                offset: None,
            },
        )
        .await
        .unwrap();
    assert!(moved.contains("\"X\""), "{moved}");
    let answered = browser
        .wait(
            &room,
            None,
            &WaitFor::Text("O".into()),
            Duration::from_secs(5),
        )
        .await
        .unwrap();
    assert!(answered.contains("\"O\""), "{answered}");

    let field = Element::Selector("input[name=say]".into());
    let said = browser
        .type_text(&room, None, Some(&field), "привет", true)
        .await
        .unwrap();
    assert!(said.contains("You said: привет"), "{said}");

    let tab = TabId::parse("t1");
    let html = browser.tab_html(&tab).await.unwrap();
    assert!(html.contains("id=\"board\""), "{html}");

    let refused = browser.open(&room, "http://localhost:9/", false).await;
    assert!(
        matches!(refused, Err(BrowserError::Refused(_))),
        "{refused:?}"
    );
    let router = Target::On {
        element: Element::Selector("a".into()),
        offset: None,
    };
    browser.click(&room, None, &router).await.unwrap();
    tokio::time::sleep(Duration::from_millis(500)).await;
    let (_, address) = browser.tab_url(&room, None).await.unwrap();
    assert!(
        !address.contains("localhost"),
        "a link must not reach a refused address: {address}"
    );

    let stranger = TabOwner::new("discord:2");
    assert_eq!(
        browser.snapshot(&stranger, None).await.unwrap_err(),
        BrowserError::NoTab
    );

    let jpeg = browser.screenshot(&tab).await.unwrap();
    assert_eq!(&jpeg[..2], &[0xFF, 0xD8], "a JPEG frame for the live view");
    browser
        .live_input(&tab, &LiveInput::Key("Tab".into()))
        .await
        .unwrap();
    browser.shutdown().await;
}
