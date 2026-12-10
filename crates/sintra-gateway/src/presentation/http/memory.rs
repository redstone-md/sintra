//! `/memory` handlers, behind the same token as the rest of the API.

use crate::domain::memory::{NewFactRequest, PeopleDto, PersonMemoryDto, PinRequest};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use sintra_memory::{Fact, Profile};
use std::sync::Arc;

type Services = State<Arc<GatewayServices>>;

/// `GET /api/v1/memory/people`.
pub async fn people(State(services): Services) -> Result<Json<PeopleDto>, ApiError> {
    Ok(Json(services.memory.people().await?))
}

/// `GET /api/v1/memory/people/{id}`.
pub async fn person(
    State(services): Services,
    Path(id): Path<String>,
) -> Result<Json<PersonMemoryDto>, ApiError> {
    Ok(Json(services.memory.person(&id).await?))
}

/// `PUT /api/v1/memory/people/{id}/profile`.
pub async fn save_profile(
    State(services): Services,
    Path(id): Path<String>,
    request: Result<Json<Profile>, JsonRejection>,
) -> Result<Json<Profile>, ApiError> {
    let Json(profile) = request?;
    Ok(Json(services.memory.save_profile(&id, &profile).await?))
}

/// `POST /api/v1/memory/people/{id}/facts`: the person's memory after it.
pub async fn add_fact(
    State(services): Services,
    Path(id): Path<String>,
    request: Result<Json<NewFactRequest>, JsonRejection>,
) -> Result<Json<PersonMemoryDto>, ApiError> {
    let Json(request) = request?;
    services.memory.add_fact(&id, &request).await?;
    Ok(Json(services.memory.person(&id).await?))
}

/// `PUT /api/v1/memory/people/{id}/facts/{fact}`.
pub async fn pin(
    State(services): Services,
    Path((id, fact)): Path<(String, i64)>,
    request: Result<Json<PinRequest>, JsonRejection>,
) -> Result<Json<Fact>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.memory.pin(&id, fact, request.pinned).await?))
}

/// `DELETE /api/v1/memory/people/{id}/facts/{fact}`.
pub async fn forget(
    State(services): Services,
    Path((id, fact)): Path<(String, i64)>,
) -> Result<StatusCode, ApiError> {
    services.memory.forget(&id, fact).await?;
    Ok(StatusCode::NO_CONTENT)
}
