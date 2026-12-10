//! Route handlers. Each delegates to one application service.

use crate::domain::catalog::{PresetsDto, SecretRequest};
use crate::domain::chat::{ChatRequest, ChatResponse, ProviderTestResult};
use crate::domain::config_view::ConfigDto;
use crate::domain::parse::ParseRequest;
use crate::domain::schedule::{JobDto, ScheduleDto};
use crate::domain::status::StatusDto;
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use sintra_catalog::ModelList;
use sintra_config::{Config, ProviderConfig};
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

/// `PUT /api/v1/config`.
pub async fn update_config(
    State(services): Services,
    request: Result<Json<Config>, JsonRejection>,
) -> Result<Json<ConfigDto>, ApiError> {
    let Json(config) = request?;
    Ok(Json(services.config.update(config)?))
}

/// `PUT /api/v1/secrets/{name}`.
pub async fn set_secret(
    State(services): Services,
    Path(name): Path<String>,
    request: Result<Json<SecretRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(request) = request?;
    services.secrets.set(&name, &request.value)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `DELETE /api/v1/secrets/{name}`.
pub async fn delete_secret(
    State(services): Services,
    Path(name): Path<String>,
) -> Result<StatusCode, ApiError> {
    services.secrets.remove(&name)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/catalog/presets`.
pub async fn presets(State(services): Services) -> Json<PresetsDto> {
    Json(services.catalog.presets())
}

/// `GET /api/v1/catalog/presets/{id}/models`.
pub async fn models(
    State(services): Services,
    Path(id): Path<String>,
) -> Result<Json<ModelList>, ApiError> {
    Ok(Json(services.catalog.models(&id).await?))
}

/// `POST /api/v1/chat`.
pub async fn chat(
    State(services): Services,
    request: Result<Json<ChatRequest>, JsonRejection>,
) -> Result<Json<ChatResponse>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.chat.send(request).await?))
}

/// `DELETE /api/v1/chat/{session}`.
pub async fn reset_chat(
    State(services): Services,
    Path(session): Path<String>,
) -> Result<StatusCode, ApiError> {
    services.chat.reset(&session).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/providers/test`.
pub async fn test_provider(
    State(services): Services,
    request: Result<Json<ProviderConfig>, JsonRejection>,
) -> Result<Json<ProviderTestResult>, ApiError> {
    let Json(config) = request?;
    Ok(Json(services.provider_test.test(config).await?))
}

/// `POST /api/v1/parse`.
pub async fn parse(
    State(services): Services,
    request: Result<Json<ParseRequest>, JsonRejection>,
) -> Result<Json<Interpretation>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.parse.parse(&request.phrase)?))
}

/// `GET /api/v1/schedule`.
pub async fn schedule(State(services): Services) -> Result<Json<ScheduleDto>, ApiError> {
    Ok(Json(services.schedule.list().await?))
}

/// `DELETE /api/v1/schedule/{id}`.
pub async fn cancel_job(
    State(services): Services,
    Path(id): Path<i64>,
) -> Result<Json<JobDto>, ApiError> {
    Ok(Json(services.schedule.cancel(id).await?))
}

/// Unknown routes under `/api/v1`.
pub async fn not_found() -> ApiError {
    ApiError::new(StatusCode::NOT_FOUND, "not found")
}
