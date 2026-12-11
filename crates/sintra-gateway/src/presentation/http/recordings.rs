//! `/api/v1/recordings` handlers, behind the same token as the rest of
//! the API. Audio is served with range requests so the player can seek.

use crate::domain::recordings::{AudioQuery, PlayBody, RecordingsDto, StartedDto};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::body::Body;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, Query, Request, State};
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse, Response};
use sintra_recording::Manifest;
use std::sync::Arc;
use tower::ServiceExt;
use tower_http::services::ServeFile;

type Services = State<Arc<GatewayServices>>;

/// `GET /api/v1/recordings`.
pub async fn list(State(services): Services) -> Result<Json<RecordingsDto>, ApiError> {
    Ok(Json(services.recordings.list().await?))
}

/// `GET /api/v1/recordings/{id}`.
pub async fn get(
    State(services): Services,
    Path(id): Path<String>,
) -> Result<Json<Manifest>, ApiError> {
    Ok(Json(services.recordings.get(&id)?))
}

/// `DELETE /api/v1/recordings/{id}`.
pub async fn remove(
    State(services): Services,
    Path(id): Path<String>,
) -> Result<Json<Manifest>, ApiError> {
    Ok(Json(services.recordings.delete(&id)?))
}

/// `GET /api/v1/recordings/{id}/audio/{layer}`: Ogg Opus with ranges;
/// `?download=1` as an attachment.
pub async fn audio(
    State(services): Services,
    Path((id, layer)): Path<(String, String)>,
    Query(query): Query<AudioQuery>,
    request: Request,
) -> Result<Response, ApiError> {
    let (path, name) = services.recordings.audio(&id, &layer)?;
    let served = ServeFile::new(path)
        .oneshot(request)
        .await
        .unwrap_or_else(|never| match never {});
    let mut response = served.map(Body::new).into_response();
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("audio/ogg; codecs=opus"),
    );
    if query.download == Some(1)
        && let Ok(value) = HeaderValue::from_str(&format!("attachment; filename=\"{name}\""))
    {
        headers.insert(header::CONTENT_DISPOSITION, value);
    }
    Ok(response)
}

/// `GET /api/v1/recordings/{id}/peaks/{layer}`: one byte per `peak_ms`.
pub async fn peaks(
    State(services): Services,
    Path((id, layer)): Path<(String, String)>,
) -> Result<impl IntoResponse, ApiError> {
    let peaks = services.recordings.peaks(&id, &layer)?;
    Ok(([(header::CONTENT_TYPE, "application/octet-stream")], peaks))
}

/// `POST /api/v1/recordings/rooms/{room}/start`.
pub async fn start(
    State(services): Services,
    Path(room): Path<String>,
) -> Result<Json<StartedDto>, ApiError> {
    let id = services.recordings.start(&room).await?;
    Ok(Json(StartedDto { id }))
}

/// `POST /api/v1/recordings/rooms/{room}/stop`.
pub async fn stop(
    State(services): Services,
    Path(room): Path<String>,
) -> Result<Json<Manifest>, ApiError> {
    Ok(Json(services.recordings.stop(&room).await?))
}

/// `POST /api/v1/recordings/{id}/play` with `{room, layer?}`.
pub async fn play(
    State(services): Services,
    Path(id): Path<String>,
    body: Result<Json<PlayBody>, JsonRejection>,
) -> Result<Json<StartedDto>, ApiError> {
    let Json(body) = body?;
    let title = services
        .recordings
        .play(&id, &body.room, body.layer.as_deref())
        .await?;
    Ok(Json(StartedDto { id: title }))
}
