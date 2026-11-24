use axum::{extract::State, http::StatusCode, Json};

use crate::models::Medication;
use crate::repositories::medication_repo::MedicationRepo;
use crate::state::AppState;

pub async fn get_medications(
    State(state): State<AppState>,
) -> Result<Json<Vec<Medication>>, (StatusCode, String)> {
    match MedicationRepo::get_all(&state.pool).await {
        Ok(data) => Ok(Json(data)),
        Err(error) => Err((StatusCode::INTERNAL_SERVER_ERROR, error.to_string())),
    }
}
