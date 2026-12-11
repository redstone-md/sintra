//! Routes, limits and static files.

use crate::presentation::http::server::GatewayServices;
use crate::presentation::http::{
    auth, browser, chatgpt, extensions, handlers, memory, metrics, recognition, recordings, sounds,
    users, voices, watches,
};
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::middleware;
use axum::routing::{delete, get, post, put};
use std::path::Path;
use std::sync::Arc;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

/// Largest accepted request body, in bytes: a configuration with many providers.
pub const BODY_LIMIT: usize = 64 * 1024;

/// Builds the application: the API, `/healthz` and, when `web_dir` is given,
/// the dashboard with `index.html` as the fallback for client-side routes.
pub fn build(services: Arc<GatewayServices>, web_dir: Option<&Path>) -> Router {
    let api = Router::new()
        .route("/status", get(handlers::status))
        .route(
            "/config",
            get(handlers::config).put(handlers::update_config),
        )
        .route(
            "/secrets/{name}",
            put(handlers::set_secret).delete(handlers::delete_secret),
        )
        .route("/catalog/presets", get(handlers::presets))
        .route("/catalog/presets/{id}/models", get(handlers::models))
        .route("/parse", post(handlers::parse))
        .route("/chat", post(handlers::chat))
        .route("/chat/{session}", delete(handlers::reset_chat))
        .route("/providers/test", post(handlers::test_provider))
        .route("/schedule", get(handlers::schedule))
        .route("/schedule/{id}", delete(handlers::cancel_job))
        .route("/watches", get(watches::list))
        .route("/watches/{id}", delete(watches::cancel))
        .route("/browser", get(browser::view))
        .route("/browser/tabs", post(browser::open))
        .route("/browser/tabs/{id}", delete(browser::close))
        .route("/browser/tabs/{id}/screenshot", get(browser::screenshot))
        .route("/browser/tabs/{id}/input", post(browser::input))
        .route("/memory/people", get(memory::people))
        .route("/memory/people/{id}", get(memory::person))
        .route("/memory/people/{id}/profile", put(memory::save_profile))
        .route("/memory/people/{id}/facts", post(memory::add_fact))
        .route(
            "/memory/people/{id}/facts/{fact}",
            put(memory::pin).delete(memory::forget),
        )
        .route(
            "/auth/chatgpt",
            get(chatgpt::status).delete(chatgpt::sign_out),
        )
        .route(
            "/auth/chatgpt/device",
            post(chatgpt::start_device).get(chatgpt::poll_device),
        )
        .route("/speech/voices", get(voices::list))
        .route("/speech/voices/settings", put(voices::update))
        .route("/speech/voices/{name}/download", post(voices::download))
        .route("/speech/voices/{name}/preview", get(voices::preview))
        .route(
            "/speech/recognition",
            get(recognition::view).put(recognition::update),
        )
        .route("/mcp", get(extensions::mcp))
        .route(
            "/mcp/servers/{name}",
            put(extensions::save_server).delete(extensions::remove_server),
        )
        .route("/mcp/test", post(extensions::test_server))
        .route(
            "/skills",
            get(extensions::skills).post(extensions::create_skill),
        )
        .route("/skills/install", post(extensions::install_skill))
        .route("/skills/active", get(extensions::active_skills))
        .route(
            "/skills/active/deactivate",
            post(extensions::deactivate_skill),
        )
        .route(
            "/skills/{name}",
            get(extensions::skill)
                .put(extensions::update_skill)
                .delete(extensions::remove_skill),
        )
        .route("/skills/{name}/copy", post(extensions::copy_skill))
        .route("/users", get(users::list))
        .route("/users/people", post(users::create))
        .route(
            "/users/people/{id}",
            put(users::update).delete(users::remove),
        )
        .route("/users/guests", put(users::guests))
        .route("/users/reload", post(users::reload))
        .route("/users/unknown/{account}", delete(users::dismiss))
        .route("/users/roles", get(users::roles).put(users::set_rules))
        .route("/sounds", get(sounds::list))
        .route("/sounds/search", get(sounds::search))
        .route("/sounds/fetch", post(sounds::fetch))
        .route("/sounds/seed", post(sounds::seed))
        .route(
            "/sounds/upload",
            post(sounds::upload).layer(DefaultBodyLimit::max(sounds::UPLOAD_LIMIT)),
        )
        .route("/sounds/{id}", put(sounds::update).delete(sounds::remove))
        .route("/sounds/{id}/audio", get(sounds::audio))
        .route("/recordings", get(recordings::list))
        .route("/recordings/rooms/{room}/start", post(recordings::start))
        .route("/recordings/rooms/{room}/stop", post(recordings::stop))
        .route(
            "/recordings/{id}",
            get(recordings::get).delete(recordings::remove),
        )
        .route("/recordings/{id}/play", post(recordings::play))
        .route("/recordings/{id}/audio/{layer}", get(recordings::audio))
        .route("/recordings/{id}/peaks/{layer}", get(recordings::peaks))
        .route("/metrics/series", get(metrics::series))
        .route("/metrics/summary", get(metrics::summary))
        .route("/metrics/live", get(metrics::live))
        .route("/metrics/stream", get(metrics::stream))
        .fallback(handlers::not_found)
        .layer(middleware::from_fn_with_state(
            services.clone(),
            auth::require_token,
        ));
    let prometheus = get(metrics::prometheus).route_layer(middleware::from_fn_with_state(
        services.clone(),
        auth::require_token,
    ));
    let mut app = Router::new()
        .route("/healthz", get(handlers::health))
        .route("/metrics", prometheus)
        .nest("/api/v1", api);
    if let Some(dir) = web_dir {
        let spa = ServeDir::new(dir).fallback(ServeFile::new(dir.join("index.html")));
        app = app.fallback_service(spa);
    }
    app.layer(DefaultBodyLimit::max(BODY_LIMIT))
        .layer(TraceLayer::new_for_http())
        .with_state(services)
}
