use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use tracing::info;

use crate::models::{CreatePrescriptionDto, PrescriptionResponse, UpdatePrescriptionDto};
use crate::repositories::prescription_repo::PrescriptionRepo;
use crate::services::prescription_service::ServiceError;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreatePrescriptionQuery {
    pub simulate_error: Option<bool>,
}

fn validate_id(id: i32) -> Result<(), (StatusCode, String)> {
    if id <= 0 {
        Err((StatusCode::BAD_REQUEST, "id debe ser mayor a 0".to_string()))
    } else {
        Ok(())
    }
}

fn map_service_error(error: ServiceError) -> (StatusCode, String) {
    match error {
        ServiceError::NotFound(id) => (
            StatusCode::NOT_FOUND,
            format!("Prescripción {} no encontrada", id),
        ),
        ServiceError::Database(error) => {
            (StatusCode::INTERNAL_SERVER_ERROR, format!("Error de base de datos: {}", error))
        }
    }
}

pub async fn create_prescription(
    State(state): State<AppState>,
    Query(query): Query<CreatePrescriptionQuery>,
    Json(dto): Json<CreatePrescriptionDto>,
) -> Result<StatusCode, (StatusCode, String)> {
    let simulate_error = query.simulate_error.unwrap_or(false);

    match state
        .proxy
        .create_prescription_transactional(
            &state.pool,
            &dto,
            simulate_error,
            "create_prescription",
        )
        .await
    {
        Ok(_) => Ok(StatusCode::CREATED),
        Err(error) => Err((StatusCode::INTERNAL_SERVER_ERROR, error.to_string())),
    }
}

pub async fn create_prescriptions_concurrent(
    State(state): State<AppState>,
    Json(dto): Json<CreatePrescriptionDto>,
) -> Result<StatusCode, (StatusCode, String)> {
    let mut tasks = Vec::new();

    for _ in 0..2 {
        let task_state = state.clone();
        let task_dto = dto.clone();

        tasks.push(tokio::spawn(async move {
            task_state
                .proxy
                .create_prescription_transactional(
                    &task_state.pool,
                    &task_dto,
                    false,
                    "create_concurrent",
                )
                .await
        }));
    }

    let mut created = 0;
    let mut errors = Vec::new();

    for task in tasks {
        match task.await {
            Ok(Ok(_)) => created += 1,
            Ok(Err(error)) => errors.push(error.to_string()),
            Err(error) => errors.push(format!("la tarea hizo panic: {}", error)),
        }
    }

    info!(
        "Concurrencia: {} prescripción(es) creada(s), {} rechazada(s)",
        created,
        errors.len()
    );

    if created == 0 {
        return Err((StatusCode::CONFLICT, errors.join("; ")));
    }

    Ok(StatusCode::CREATED)
}

pub async fn get_prescriptions(
    State(state): State<AppState>,
) -> Result<Json<Vec<PrescriptionResponse>>, (StatusCode, String)> {
    match PrescriptionRepo::get_all(&state.pool).await {
        Ok(data) => Ok(Json(data)),
        Err(error) => Err((StatusCode::INTERNAL_SERVER_ERROR, error.to_string())),
    }
}

pub async fn get_prescription(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<Json<PrescriptionResponse>, (StatusCode, String)> {
    validate_id(id)?;

    match state.service.get_by_id(&state.pool, id).await {
        Ok(data) => Ok(Json(data)),
        Err(error) => Err(map_service_error(error)),
    }
}

pub async fn update_prescription(
    State(state): State<AppState>,
    Path(id): Path<i32>,
    Json(dto): Json<UpdatePrescriptionDto>,
) -> Result<Json<PrescriptionResponse>, (StatusCode, String)> {
    validate_id(id)?;

    match state.service.update(&state.pool, id, &dto).await {
        Ok(data) => Ok(Json(data)),
        Err(error) => Err(map_service_error(error)),
    }
}

pub async fn delete_prescription(
    State(state): State<AppState>,
    Path(id): Path<i32>,
) -> Result<StatusCode, (StatusCode, String)> {
    validate_id(id)?;

    match state.service.delete(&state.pool, id).await {
        Ok(()) => Ok(StatusCode::NO_CONTENT),
        Err(error) => Err(map_service_error(error)),
    }
}
