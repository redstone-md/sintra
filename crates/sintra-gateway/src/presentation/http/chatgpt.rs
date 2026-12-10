//! `/auth/chatgpt` handlers, behind the same token as the rest of the API.

use crate::domain::chatgpt::{ChatgptStatusDto, DevicePollDto, DeviceStartDto};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;
use std::sync::Arc;

type Services = State<Arc<GatewayServices>>;

/// `GET /api/v1/auth/chatgpt`.
pub async fn status(State(services): Services) -> Result<Json<ChatgptStatusDto>, ApiError> {
    Ok(Json(services.chatgpt.status().await?))
}

/// `DELETE /api/v1/auth/chatgpt`.
pub async fn sign_out(State(services): Services) -> Result<StatusCode, ApiError> {
    services.chatgpt.sign_out().await?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/auth/chatgpt/device`.
pub async fn start_device(State(services): Services) -> Result<Json<DeviceStartDto>, ApiError> {
    Ok(Json(services.chatgpt.start().await?))
}

/// `GET /api/v1/auth/chatgpt/device`.
pub async fn poll_device(State(services): Services) -> Result<Json<DevicePollDto>, ApiError> {
    Ok(Json(services.chatgpt.poll().await?))
}
