//! `/speech/voices` handlers, behind the same token as the rest of the API.

use crate::domain::voices::{PreviewQuery, VoiceSettingsRequest, VoicesDto};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use std::sync::Arc;

type Services = State<Arc<GatewayServices>>;

/// `GET /api/v1/speech/voices`.
pub async fn list(State(services): Services) -> Json<VoicesDto> {
    Json(services.voices.list())
}

/// `PUT /api/v1/speech/voices/settings`.
pub async fn update(
    State(services): Services,
    request: Result<Json<VoiceSettingsRequest>, JsonRejection>,
) -> Result<Json<VoicesDto>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.voices.update(request)?))
}

/// `POST /api/v1/speech/voices/{name}/download`: 202, progress in the list.
pub async fn download(
    State(services): Services,
    Path(name): Path<String>,
) -> Result<StatusCode, ApiError> {
    services.voices.download(&name)?;
    Ok(StatusCode::ACCEPTED)
}

/// `GET /api/v1/speech/voices/{name}/preview?rate=120`: a WAV file.
pub async fn preview(
    State(services): Services,
    Path(name): Path<String>,
    Query(query): Query<PreviewQuery>,
) -> Result<impl IntoResponse, ApiError> {
    let wav = services.voices.preview(&name, query.rate).await?;
    Ok(([(header::CONTENT_TYPE, "audio/wav")], wav))
}
