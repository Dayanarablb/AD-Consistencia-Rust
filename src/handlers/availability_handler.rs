use axum::{
    extract::{Extension, Path, Query, State},
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};

use crate::adapters::external_pharmacy::{ExternalFailureKind, ExternalMode};
use crate::errors::{ApiResult, AppError, RequestId};
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct AvailabilityQuery {
    simulate_invalid: Option<bool>,
    simulate_timeout: Option<bool>,
}

pub async fn check_availability(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(medication_id): Path<i32>,
    Query(query): Query<AvailabilityQuery>,
) -> ApiResult<Json<Value>> {
    if medication_id <= 0 {
        return Err(AppError::validation("medication_id debe ser mayor a 0.")
            .with_request_id(&request_id));
    }

    let mode = if query.simulate_invalid.unwrap_or(false) {
        ExternalMode::InvalidResponse
    } else if query.simulate_timeout.unwrap_or(false) {
        ExternalMode::Timeout
    } else {
        ExternalMode::Normal
    };

    let circuit_state = state.circuit.state_name().await;

    match state
        .circuit
        .check_availability(medication_id, mode)
        .await
    {
        Ok(available) => Ok(Json(json!({
            "circuit": circuit_state,
            "available": available,
        }))),
        Err(failure) => {
            let error = match failure.kind {
                ExternalFailureKind::InvalidResponse => AppError::bad_gateway(format!(
                    "{} (circuito {})",
                    failure.message, circuit_state
                )),
                ExternalFailureKind::Timeout => AppError::gateway_timeout(format!(
                    "{} (circuito {})",
                    failure.message, circuit_state
                )),
                ExternalFailureKind::Unavailable => AppError::service_unavailable(format!(
                    "{} (circuito {})",
                    failure.message, circuit_state
                )),
            };
            Err(error.with_request_id(&request_id))
        }
    }
}
