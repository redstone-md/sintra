//! Browser sign-in: the redirect lands on a one-shot local server, or the
//! user pastes the address when the browser runs on another machine.

use axum::Router;
use axum::extract::{OriginalUri, State};
use axum::response::Html;
use axum::routing::get;
use sintra_config::ChatgptTokens;
use sintra_llm::{CALLBACK_PORT, ChatgptOAuth};
use std::net::{Ipv4Addr, SocketAddr};
use tokio::sync::mpsc;

/// Runs the sign-in and returns the tokens.
pub async fn login(oauth: &ChatgptOAuth) -> anyhow::Result<ChatgptTokens> {
    let login = oauth.browser_login();
    println!(
        "Open this address in a browser and sign in with your ChatGPT account:\n\n{}\n\n\
         The browser returns to http://localhost:{CALLBACK_PORT}. If it runs on another \
         machine, that page fails to load: paste its address here and press Enter.",
        login.url
    );
    let (sender, mut received) = mpsc::channel::<String>(4);
    let server = callback_server(sender.clone()).await;
    std::thread::spawn(move || {
        let mut line = String::new();
        if std::io::stdin().read_line(&mut line).is_ok() {
            let _ = sender.blocking_send(line);
        }
    });
    let redirected = received
        .recv()
        .await
        .ok_or_else(|| anyhow::anyhow!("no sign-in callback arrived"))?;
    if let Some(server) = server {
        server.abort();
    }
    let code = login.code_from(&redirected)?;
    Ok(oauth.finish_browser_login(login, &code).await?)
}

/// Serves `/auth/callback` on localhost until the first callback. Without
/// the port (taken, or no loopback) only pasting works.
async fn callback_server(sender: mpsc::Sender<String>) -> Option<tokio::task::JoinHandle<()>> {
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, CALLBACK_PORT));
    let listener = match tokio::net::TcpListener::bind(address).await {
        Ok(listener) => listener,
        Err(error) => {
            eprintln!("Cannot listen on {address} ({error}); paste the address instead.");
            return None;
        }
    };
    let app = Router::new()
        .route("/auth/callback", get(callback))
        .with_state(sender);
    Some(tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    }))
}

async fn callback(
    State(sender): State<mpsc::Sender<String>>,
    OriginalUri(uri): OriginalUri,
) -> Html<&'static str> {
    let _ = sender
        .send(format!("http://localhost:{CALLBACK_PORT}{uri}"))
        .await;
    Html("<p>Sintra received the sign-in. You can close this tab and return to the terminal.</p>")
}
