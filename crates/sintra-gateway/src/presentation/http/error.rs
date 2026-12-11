//! JSON error responses: `{"error": "..."}`.

use crate::domain::error::GatewayError;
use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use serde::Serialize;
use sintra_browser::BrowserError;
use sintra_catalog::CatalogError;
use sintra_identity::PolicyError;
use sintra_llm::AuthError;
use sintra_scheduler::{ScheduleError, WatchError};
use sintra_shared::ErrorKind;
use sintra_skills::SkillError;

/// An error as the API returns it.
#[derive(Debug)]
pub struct ApiError {
    status: StatusCode,
    message: String,
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    error: &'a str,
}

impl ApiError {
    /// An error with the given status and message.
    pub fn new(status: StatusCode, message: impl Into<String>) -> Self {
        Self {
            status,
            message: message.into(),
        }
    }
}

impl From<GatewayError> for ApiError {
    fn from(error: GatewayError) -> Self {
        let status = match error {
            GatewayError::Unauthorized => StatusCode::UNAUTHORIZED,
            GatewayError::PhraseTooLong { .. } => StatusCode::BAD_REQUEST,
            GatewayError::InvalidConfig(_) => StatusCode::UNPROCESSABLE_ENTITY,
            GatewayError::InvalidSecretName
            | GatewayError::EmptySecret
            | GatewayError::InvalidMessage { .. }
            | GatewayError::InvalidQuery(_) => StatusCode::BAD_REQUEST,
            GatewayError::Llm(_) | GatewayError::Speech(_) => StatusCode::SERVICE_UNAVAILABLE,
            GatewayError::UnknownVoice(_) => StatusCode::NOT_FOUND,
            GatewayError::Cancelled => StatusCode::CONFLICT,
            GatewayError::Catalog(CatalogError::UnknownPreset(_)) => StatusCode::NOT_FOUND,
            GatewayError::Catalog(CatalogError::Unavailable(_)) => StatusCode::BAD_GATEWAY,
            GatewayError::ChatgptAuth(ref auth) => match auth {
                AuthError::Network(_) | AuthError::Refused(_) => StatusCode::BAD_GATEWAY,
                AuthError::CodeExpired => StatusCode::GONE,
                AuthError::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR,
                _ => StatusCode::CONFLICT,
            },
            GatewayError::Schedule(ref schedule) => match schedule {
                ScheduleError::NotFound => StatusCode::NOT_FOUND,
                ScheduleError::Disabled => StatusCode::SERVICE_UNAVAILABLE,
                ScheduleError::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR,
                _ => StatusCode::BAD_REQUEST,
            },
            GatewayError::Watch(ref watch) => match watch {
                WatchError::NotFound => StatusCode::NOT_FOUND,
                WatchError::Disabled => StatusCode::SERVICE_UNAVAILABLE,
                WatchError::Storage(_) => StatusCode::INTERNAL_SERVER_ERROR,
                _ => StatusCode::BAD_REQUEST,
            },
            GatewayError::NotFound(_) => StatusCode::NOT_FOUND,
            GatewayError::Memory(ref memory) => match memory.kind() {
                ErrorKind::Invalid => StatusCode::UNPROCESSABLE_ENTITY,
                ErrorKind::NotFound => StatusCode::NOT_FOUND,
                _ => StatusCode::INTERNAL_SERVER_ERROR,
            },
            GatewayError::Skill(ref skill) => skill_status(skill),
            GatewayError::Sound(ref sound) | GatewayError::Recording(ref sound) => {
                match sound.kind() {
                    ErrorKind::Invalid => StatusCode::UNPROCESSABLE_ENTITY,
                    ErrorKind::NotFound => StatusCode::NOT_FOUND,
                    ErrorKind::Unavailable => StatusCode::BAD_GATEWAY,
                    _ => StatusCode::INTERNAL_SERVER_ERROR,
                }
            }
            GatewayError::Browser(ref browser) => browser_status(browser),
            GatewayError::Acl(ref acl) => acl_status(acl),
            GatewayError::WeakToken { .. } | GatewayError::Storage(_) => {
                StatusCode::INTERNAL_SERVER_ERROR
            }
        };
        Self::new(status, error.to_string())
    }
}

fn skill_status(error: &SkillError) -> StatusCode {
    match error {
        SkillError::NotFound(_) | SkillError::NotRemovable(_) => StatusCode::NOT_FOUND,
        SkillError::Disabled(_) | SkillError::NotEditable(_) => StatusCode::FORBIDDEN,
        SkillError::Exists(_) => StatusCode::CONFLICT,
        SkillError::InvalidName(_) | SkillError::Invalid(_) | SkillError::InvalidSource(_) => {
            StatusCode::UNPROCESSABLE_ENTITY
        }
        SkillError::AlreadyInstalled(_) | SkillError::Changed => StatusCode::CONFLICT,
        SkillError::Download(_) => StatusCode::BAD_GATEWAY,
        SkillError::TooLarge(_) => StatusCode::PAYLOAD_TOO_LARGE,
        SkillError::NoDataDir | SkillError::NoWorkspace | SkillError::Io(_) => {
            StatusCode::INTERNAL_SERVER_ERROR
        }
    }
}

fn acl_status(error: &PolicyError) -> StatusCode {
    match error {
        PolicyError::UnknownPerson(_) => StatusCode::NOT_FOUND,
        PolicyError::LastOwner => StatusCode::CONFLICT,
        PolicyError::Read { .. } | PolicyError::Write { .. } => StatusCode::INTERNAL_SERVER_ERROR,
        _ => StatusCode::UNPROCESSABLE_ENTITY,
    }
}

fn browser_status(error: &BrowserError) -> StatusCode {
    match error {
        BrowserError::Disabled | BrowserError::NotInstalled { .. } => {
            StatusCode::SERVICE_UNAVAILABLE
        }
        BrowserError::Launch(_) | BrowserError::Page(_) => StatusCode::BAD_GATEWAY,
        BrowserError::NoTab | BrowserError::UnknownTab(_) | BrowserError::NoElement(_) => {
            StatusCode::NOT_FOUND
        }
        BrowserError::Refused(_) | BrowserError::EvalDisabled => StatusCode::FORBIDDEN,
        BrowserError::TooManyTabs(_) => StatusCode::CONFLICT,
        BrowserError::Timeout(_) | BrowserError::Invalid(_) => StatusCode::BAD_REQUEST,
    }
}

impl From<JsonRejection> for ApiError {
    fn from(rejection: JsonRejection) -> Self {
        Self::new(rejection.status(), rejection.body_text())
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = ErrorBody {
            error: &self.message,
        };
        (self.status, Json(body)).into_response()
    }
}
