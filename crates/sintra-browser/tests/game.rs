//! The browser against a local mini-game: open, read, click, type, the
//! navigation guard and tab ownership. Skips when no Chrome or Chromium is
//! installed.

use async_trait::async_trait;
use sintra_browser::{
    BrowserError, BrowserService, BrowserSettings, Click, Element, NavigationGuard, TabOwner,
    WaitFor, browser_installed,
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

#[tokio::test(flavor = "multi_thread")]
async fn the_agent_plays_a_local_board_game() {
    if !browser_installed() {
        eprintln!("skipped: no Chrome or Chromium found");
        return;
    }
    let profile = tempfile::tempdir().unwrap();
    let config = BrowserConfig {
        enabled: true,
        // Chrome refuses its sandbox as root, which CI containers are.
        sandbox: false,
        allowed_hosts: vec!["127.0.0.1".into()],
        ..BrowserConfig::default()
    };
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
            &Click::On {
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

    let tab = sintra_browser::TabId::parse("t1");
    assert!(
        browser
            .tab_html(&tab)
            .await
            .unwrap()
            .contains("id=\"board\"")
    );

    let refused = browser.open(&room, "http://localhost:9/", false).await;
    assert!(
        matches!(refused, Err(BrowserError::Refused(_))),
        "{refused:?}"
    );
    let router = Element::Selector("a".into());
    let after = browser
        .click(
            &room,
            None,
            &Click::On {
                element: router,
                offset: None,
            },
        )
        .await
        .unwrap();
    assert!(
        !after.contains("· http://10.0.0.1"),
        "a link must not reach a private address: {after}"
    );

    let stranger = TabOwner::new("discord:2");
    assert_eq!(
        browser.snapshot(&stranger, None).await.unwrap_err(),
        BrowserError::NoTab
    );

    let jpeg = browser.screenshot(&tab).await.unwrap();
    assert_eq!(&jpeg[..2], &[0xFF, 0xD8], "a JPEG frame for the live view");
    browser.shutdown().await;
}
