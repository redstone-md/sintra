//! `/mcp` and `/skills` handlers, behind the same token as the rest of the API.

use crate::domain::extensions::{
    DeactivateRequest, InstallRequest, InstallResponse, McpDto, SkillDto,
};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use sintra_config::McpServerConfig;
use sintra_mcp::ProbeReport;
use sintra_skills::ConversationSkills;
use std::sync::Arc;

type Services = State<Arc<GatewayServices>>;

/// `GET /api/v1/mcp`.
pub async fn mcp(State(services): Services) -> Json<McpDto> {
    Json(services.mcp.view())
}

/// `PUT /api/v1/mcp/servers/{name}`.
pub async fn save_server(
    State(services): Services,
    Path(name): Path<String>,
    request: Result<Json<McpServerConfig>, JsonRejection>,
) -> Result<Json<McpDto>, ApiError> {
    let Json(entry) = request?;
    Ok(Json(services.mcp.save(&name, entry)?))
}

/// `DELETE /api/v1/mcp/servers/{name}`.
pub async fn remove_server(
    State(services): Services,
    Path(name): Path<String>,
) -> Result<StatusCode, ApiError> {
    services.mcp.remove(&name)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `POST /api/v1/mcp/test`.
pub async fn test_server(
    State(services): Services,
    request: Result<Json<McpServerConfig>, JsonRejection>,
) -> Result<Json<ProbeReport>, ApiError> {
    let Json(entry) = request?;
    Ok(Json(services.mcp.test(entry).await?))
}

/// `GET /api/v1/skills`.
pub async fn skills(State(services): Services) -> Json<Vec<SkillDto>> {
    Json(services.skills.list())
}

/// `POST /api/v1/skills/install`.
pub async fn install_skill(
    State(services): Services,
    request: Result<Json<InstallRequest>, JsonRejection>,
) -> Result<Json<InstallResponse>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.skills.install(request).await?))
}

/// `DELETE /api/v1/skills/{name}`.
pub async fn remove_skill(
    State(services): Services,
    Path(name): Path<String>,
) -> Result<StatusCode, ApiError> {
    services.skills.remove(&name)?;
    Ok(StatusCode::NO_CONTENT)
}

/// `GET /api/v1/skills/active`.
pub async fn active_skills(
    State(services): Services,
) -> Result<Json<Vec<ConversationSkills>>, ApiError> {
    Ok(Json(services.skills.active().await?))
}

/// `POST /api/v1/skills/active/deactivate`.
pub async fn deactivate_skill(
    State(services): Services,
    request: Result<Json<DeactivateRequest>, JsonRejection>,
) -> Result<Json<Vec<ConversationSkills>>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.skills.deactivate(request).await?))
}
