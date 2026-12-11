//! `/users` handlers: people, guests and role rules of `acl.toml`.

use crate::domain::users::{RolesDto, RulesRequest, UsersDto};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use sintra_identity::{GuestsEntry, PersonEntry};
use std::sync::Arc;

type Services = State<Arc<GatewayServices>>;
type Body<T> = Result<Json<T>, JsonRejection>;

/// `GET /api/v1/users`.
pub async fn list(State(services): Services) -> Result<Json<UsersDto>, ApiError> {
    Ok(Json(services.users.view()?))
}

/// `POST /api/v1/users/people`.
pub async fn create(
    State(services): Services,
    request: Body<PersonEntry>,
) -> Result<(StatusCode, Json<UsersDto>), ApiError> {
    let Json(person) = request?;
    Ok((
        StatusCode::CREATED,
        Json(services.users.save_person(None, person)?),
    ))
}

/// `PUT /api/v1/users/people/{id}`.
pub async fn update(
    State(services): Services,
    Path(id): Path<String>,
    request: Body<PersonEntry>,
) -> Result<Json<UsersDto>, ApiError> {
    let Json(person) = request?;
    Ok(Json(services.users.save_person(Some(&id), person)?))
}

/// `DELETE /api/v1/users/people/{id}`.
pub async fn remove(
    State(services): Services,
    Path(id): Path<String>,
) -> Result<Json<UsersDto>, ApiError> {
    Ok(Json(services.users.remove_person(&id)?))
}

/// `PUT /api/v1/users/guests`: `null` ignores unknown senders.
pub async fn guests(
    State(services): Services,
    request: Body<Option<GuestsEntry>>,
) -> Result<Json<UsersDto>, ApiError> {
    let Json(guests) = request?;
    Ok(Json(services.users.set_guests(guests)?))
}

/// `POST /api/v1/users/reload`.
pub async fn reload(State(services): Services) -> Result<Json<UsersDto>, ApiError> {
    Ok(Json(services.users.reload()?))
}

/// `DELETE /api/v1/users/unknown/{account}`.
pub async fn dismiss(
    State(services): Services,
    Path(account): Path<String>,
) -> Result<StatusCode, ApiError> {
    services.users.dismiss(&account)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/users/roles`.
pub async fn roles(State(services): Services) -> Result<Json<RolesDto>, ApiError> {
    Ok(Json(services.users.roles()?))
}

/// `PUT /api/v1/users/roles`.
pub async fn set_rules(
    State(services): Services,
    request: Body<RulesRequest>,
) -> Result<Json<RolesDto>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.users.set_rules(request)?))
}
