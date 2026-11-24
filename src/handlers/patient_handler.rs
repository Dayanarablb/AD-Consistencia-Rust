use axum::{extract::State, http::StatusCode, Json};

use crate::models::Patient;
use crate::repositories::patient_repo::PatientRepo;
use crate::state::AppState;

pub async fn get_patients(
    State(state): State<AppState>,
) -> Result<Json<Vec<Patient>>, (StatusCode, String)> {
    match PatientRepo::get_all(&state.pool).await {
        Ok(data) => Ok(Json(data)),
        Err(error) => Err((StatusCode::INTERNAL_SERVER_ERROR, error.to_string())),
    }
}
