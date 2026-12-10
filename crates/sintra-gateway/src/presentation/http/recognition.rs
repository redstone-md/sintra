//! `/speech/recognition` handlers, behind the same token as the rest of the API.

use crate::domain::recognition::{RecognitionDto, RecognitionRequest};
use crate::presentation::http::error::ApiError;
use crate::presentation::http::server::GatewayServices;
use axum::Json;
use axum::extract::State;
use axum::extract::rejection::JsonRejection;
use std::sync::Arc;

type Services = State<Arc<GatewayServices>>;

/// `GET /api/v1/speech/recognition`.
pub async fn view(State(services): Services) -> Json<RecognitionDto> {
    Json(services.recognition.view())
}

/// `PUT /api/v1/speech/recognition`.
pub async fn update(
    State(services): Services,
    request: Result<Json<RecognitionRequest>, JsonRejection>,
) -> Result<Json<RecognitionDto>, ApiError> {
    let Json(request) = request?;
    Ok(Json(services.recognition.update(request)?))
}
