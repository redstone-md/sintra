//! `/api/v1/sounds` handlers, behind the same token as the rest of the API.

use crate::domain::sounds::{FetchBody, SearchDto, SearchQuery, SoundsDto, UploadQuery};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::body::Bytes;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, State};
use axum::http::header;
use axum::response::IntoResponse;
use sintra_soundpad::{SeedReport, SoundChange, SoundEntry};
use std::sync::Arc;

type Services = State<Arc<GatewayServices>>;

/// Largest upload, in bytes; the same cap as internet downloads.
pub const UPLOAD_LIMIT: usize = 5 * 1024 * 1024;

/// `GET /api/v1/sounds`.
pub async fn list(State(services): Services) -> Json<SoundsDto> {
    Json(services.sounds.list())
}

/// `GET /api/v1/sounds/search?q=`.
pub async fn search(
    State(services): Services,
    Query(query): Query<SearchQuery>,
) -> Result<Json<SearchDto>, ApiError> {
    Ok(Json(services.sounds.search(&query.q).await?))
}

/// `POST /api/v1/sounds/fetch`.
pub async fn fetch(
    State(services): Services,
    body: Result<Json<FetchBody>, JsonRejection>,
) -> Result<Json<SoundEntry>, ApiError> {
    let Json(body) = body?;
    Ok(Json(services.sounds.fetch(body).await?))
}

/// `POST /api/v1/sounds/seed`: the starter pack.
pub async fn seed(State(services): Services) -> Json<SeedReport> {
    Json(services.sounds.seed().await)
}

/// `POST /api/v1/sounds/upload?name=&ext=` with the file as the body.
pub async fn upload(
    State(services): Services,
    Query(query): Query<UploadQuery>,
    body: Bytes,
) -> Result<Json<SoundEntry>, ApiError> {
    let sound = services
        .sounds
        .upload(&query.name, &query.ext, &body)
        .await?;
    Ok(Json(sound))
}

/// `PUT /api/v1/sounds/{id}`: name, aliases, tags.
pub async fn update(
    State(services): Services,
    Path(id): Path<String>,
    change: Result<Json<SoundChange>, JsonRejection>,
) -> Result<Json<SoundEntry>, ApiError> {
    let Json(change) = change?;
    Ok(Json(services.sounds.update(&id, change)?))
}

/// `DELETE /api/v1/sounds/{id}`.
pub async fn remove(
    State(services): Services,
    Path(id): Path<String>,
) -> Result<Json<SoundEntry>, ApiError> {
    Ok(Json(services.sounds.remove(&id)?))
}

/// `GET /api/v1/sounds/{id}/audio`: the file, for the browser to play.
pub async fn audio(
    State(services): Services,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let (bytes, mime) = services.sounds.audio(&id).await?;
    Ok(([(header::CONTENT_TYPE, mime)], bytes))
}
