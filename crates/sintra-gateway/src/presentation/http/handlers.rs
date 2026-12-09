//! Route handlers. Each delegates to one application service.

use crate::domain::config_view::ConfigDto;
use crate::domain::parse::ParseRequest;
use crate::domain::status::StatusDto;
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use sintra_voice::Interpretation;
use std::sync::Arc;

type Services = State<Arc<GatewayServices>>;

/// `GET /healthz`.
pub async fn health() -> &'static str {
    "ok"
}

/// `GET /api/v1/status`.
pub async fn status(State(services): Services) -> Json<StatusDto> {
    Json(services.status.status())
}

/// `GET /api/v1/config`.
pub async fn config(State(services): Services) -> Json<ConfigDto> {
    Json(services.config.view())
}

/// `POST /api/v1/parse`.
pub async fn parse(
    State(services): Services,
    request: Result<Json<ParseRequest>, JsonRejection>,
) -> Result<Json<Interpretation>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.parse.parse(&request.phrase)?))
}

/// Unknown routes under `/api/v1`.
pub async fn not_found() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "not found")
}
