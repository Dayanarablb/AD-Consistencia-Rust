use axum::{
    extract::{Extension, Path, Query, State},
    http::StatusCode,
    Json,
};
use serde::Deserialize;
use serde_json::{json, Value};
use tracing::info;

use crate::errors::{ApiResult, AppError, RequestId, WithRequestId};
use crate::models::{CreatePrescriptionDto, UpdatePrescriptionDto};
use crate::repositories::prescription_repo::PrescriptionRepo;
use crate::state::AppState;

#[derive(Debug, Deserialize)]
pub struct CreatePrescriptionQuery {
    pub simulate_error: Option<bool>,
    pub simulate_unexpected: Option<bool>,
}

fn validate_id(id: i32) -> Result<(), AppError> {
    if id <= 0 {
        return Err(AppError::validation("El id debe ser mayor a 0."));
    }
    Ok(())
}

pub async fn create_prescription(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Query(query): Query<CreatePrescriptionQuery>,
    Json(dto): Json<CreatePrescriptionDto>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    dto.validate().with_request_id(&request_id)?;

    let prescription_id = state
        .proxy
        .create_prescription_transactional(
            &state.pool,
            &dto,
            query.simulate_error.unwrap_or(false),
            query.simulate_unexpected.unwrap_or(false),
            "create_prescription",
        )
        .await
        .with_request_id(&request_id)?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Prescripción creada correctamente.",
            "prescriptionId": prescription_id,
        })),
    ))
}

pub async fn create_prescriptions_concurrent(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Json(dto): Json<CreatePrescriptionDto>,
) -> ApiResult<(StatusCode, Json<Value>)> {
    dto.validate().with_request_id(&request_id)?;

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
                    false,
                    "create_concurrent",
                )
                .await
        }));
    }

    let mut created = 0;
    let mut rejected_codes: Vec<&'static str> = Vec::new();

    for task in tasks {
        match task.await {
            Ok(Ok(_)) => created += 1,
            Ok(Err(error)) => rejected_codes.push(error.code),
            Err(join_error) => {
                info!(%join_error, "la tarea concurrente hizo panic");
                rejected_codes.push("INTERNAL_ERROR");
            }
        }
    }

    info!(
        request_id = %request_id.0,
        created,
        rejected = rejected_codes.len(),
        "resultado de prueba concurrente"
    );

    if created == 0 {
        return Err(AppError::conflict(
            "Ambas inserciones concurrentes fueron rechazadas; no se modificaron datos.",
        )
        .with_details(format!("códigos rechazados: {:?}", rejected_codes))
        .with_request_id(&request_id));
    }

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Una inserción fue confirmada; la otra fue rechazada por conflicto de negocio.",
            "created": created,
            "rejected": rejected_codes.len(),
            "rejectedCodes": rejected_codes,
        })),
    ))
}

pub async fn get_prescriptions(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
) -> ApiResult<Json<Value>> {
    let data = PrescriptionRepo::get_all(&state.pool)
        .await
        .map_err(AppError::from)
        .with_request_id(&request_id)?;
    Ok(Json(json!(data)))
}

pub async fn get_prescription(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(id): Path<i32>,
) -> ApiResult<Json<Value>> {
    validate_id(id).with_request_id(&request_id)?;

    let data = state
        .service
        .get_by_id(&state.pool, id)
        .await
        .with_request_id(&request_id)?;
    Ok(Json(json!(data)))
}

pub async fn update_prescription(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(id): Path<i32>,
    Json(dto): Json<UpdatePrescriptionDto>,
) -> ApiResult<Json<Value>> {
    validate_id(id).with_request_id(&request_id)?;
    dto.validate().with_request_id(&request_id)?;

    let data = state
        .service
        .update(&state.pool, id, &dto)
        .await
        .with_request_id(&request_id)?;
    Ok(Json(json!(data)))
}

pub async fn delete_prescription(
    State(state): State<AppState>,
    Extension(request_id): Extension<RequestId>,
    Path(id): Path<i32>,
) -> ApiResult<StatusCode> {
    validate_id(id).with_request_id(&request_id)?;

    state
        .service
        .delete(&state.pool, id)
        .await
        .with_request_id(&request_id)?;
    Ok(StatusCode::NO_CONTENT)
}
