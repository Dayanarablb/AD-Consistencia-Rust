use axum::{
    extract::{Extension, State},
    Json,
};
use serde_json::{json, Value};

use crate::errors::{ApiResult, AppError, RequestId, WithRequestId};
use crate::repositories::medication_repo::MedicationRepo;
use crate::state::AppState;

pub async fn get_medications(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Json<Value>> {
    let data = MedicationRepo::get_all(&state.pool)
        .await
        .map_err(AppError::from)
        .with_request_id(&request_id)?;
    Ok(Json(json!(data)))
}
