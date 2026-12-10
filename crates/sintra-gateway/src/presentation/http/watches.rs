//! `/api/v1/watches`: the watches the agent set, and cancelling one.

use crate::domain::watch::{WatchDto, WatchesDto};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::{Path, State};
use std::sync::Arc;

/// `GET /api/v1/watches`.
pub async fn list(
    State(services): State<Arc<GatewayServices>>,
) -> Result<Json<WatchesDto>, ApiError> {
    Ok(Json(services.watches.list().await?))
}

/// `DELETE /api/v1/watches/{id}`.
pub async fn cancel(
    State(services): State<Arc<GatewayServices>>,
    Path(id): Path<i64>,
) -> Result<Json<WatchDto>, ApiError> {
    Ok(Json(services.watches.cancel(id).await?))
}
