//! Middleware that guards `/api/v1`.

use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::extract::{Request, State};
use axum::http::header::AUTHORIZATION;
use axum::middleware::Next;
use axum::response::Response;
use std::sync::Arc;

/// Rejects requests without the bearer token before they reach a handler.
pub async fn require_token(
    State(services): State<Arc<GatewayServices>>,
    request: Request,
    next: Next,
) -> Result<Response, ApiError> {
    let header = request
        .headers()
        .get(AUTHORIZATION)
        .and_then(|value| value.to_str().ok());
    services.auth.authorize(header)?;
    Ok(next.run(request).await)
}
