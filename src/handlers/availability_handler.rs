use axum::{
    extract::{Path, State},
    http::StatusCode,
    Json,
};
use serde_json::{json, Value};

use crate::state::AppState;

pub async fn check_availability(
    State(state): State<AppState>,
    Path(medication_id): Path<i32>,
) -> Result<Json<Value>, (StatusCode, String)> {
    let circuit_state = state.circuit.state_name().await;

    match state.circuit.check_availability(medication_id).await {
        Ok(available) => Ok(Json(json!({
            "circuit": circuit_state,
            "available": available,
        }))),
        Err(error) => Err((
            StatusCode::SERVICE_UNAVAILABLE,
            format!("{} (circuito {})", error, circuit_state),
        )),
    }
}
