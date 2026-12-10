//! `/api/v1/browser`: the tabs of the built-in browser and their live view.

use crate::domain::browser::{BrowserDto, InputRequest, OpenRequest};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::{StatusCode, header};
use axum::response::IntoResponse;
use std::sync::Arc;

type Services = State<Arc<GatewayServices>>;

/// `GET /api/v1/browser`.
pub async fn view(State(services): Services) -> Json<BrowserDto> {
    Json(services.browser.view().await)
}

/// `POST /api/v1/browser/tabs`.
pub async fn open(
    State(services): Services,
    request: Result<Json<OpenRequest>, JsonRejection>,
) -> Result<Json<BrowserDto>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.browser.open(&request.url).await?))
}

/// `DELETE /api/v1/browser/tabs/{id}`.
pub async fn close(
    State(services): Services,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    services.browser.close(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/browser/tabs/{id}/screenshot`: a JPEG, never cached.
pub async fn screenshot(
    State(services): Services,
    Path(id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let jpeg = services.browser.screenshot(&id).await?;
    let headers = [
        (header::CONTENT_TYPE, "image/jpeg"),
        (header::CACHE_CONTROL, "no-store"),
    ];
    Ok((headers, jpeg))
}

/// `POST /api/v1/browser/tabs/{id}/input`.
pub async fn input(
    State(services): Services,
    Path(id): Path<String>,
    request: Result<Json<InputRequest>, JsonRejection>,
) -> Result<StatusCode, ApiError> {
    let Json(request) = request?;
    services.browser.input(&id, request).await?;
    Ok(StatusCode::NO_CONTENT)
}
