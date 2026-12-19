use sqlx::PgPool;
use tracing::info;

use crate::errors::{ApiResult, AppError};
use crate::models::{CreatePrescriptionDto, PrescriptionResponse, UpdatePrescriptionDto};
use crate::observers::Observer;
use crate::repositories::prescription_repo::PrescriptionRepo;

pub struct PrescriptionService {
    observers: Vec<Box<dyn Observer>>,
}

impl PrescriptionService {
    pub fn new(observers: Vec<Box<dyn Observer>>) -> Self {
        Self { observers }
    }

    fn notify(&self, event: &str) {
        for observer in &self.observers {
            observer.update(event);
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn create_prescription_transactional(
        &self,
        pool: &PgPool,
        dto: &CreatePrescriptionDto,
        force_rollback: bool,
        simulate_unexpected: bool,
    ) -> ApiResult<i32> {
        let mut tx = pool.begin().await?;

        if PrescriptionRepo::lock_and_check_duplicate(&mut tx, dto.patient_id, dto.medication_id)
            .await?
        {
            tx.rollback().await?;
            return Err(AppError::conflict(
                "Ya existe una prescripción para este paciente y medicamento.",
            )
            .with_details("Conflicto de negocio detectado antes del INSERT."));
        }

        let prescription_id = sqlx::query_scalar::<_, i32>(
            r#"
            INSERT INTO prescriptions (
                patient_id,
                medication_id,
                directions,
                quantity,
                prescriber_id,
                pharmacy_id,
                fill_date,
                days_supply,
                refills_remaining
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
            RETURNING prescription_id
            "#,
        )
        .bind(dto.patient_id)
        .bind(dto.medication_id)
        .bind(&dto.directions)
        .bind(dto.quantity)
        .bind(dto.prescriber_id)
        .bind(dto.pharmacy_id)
        .bind(dto.fill_date)
        .bind(dto.days_supply)
        .bind(dto.refills_remaining)
        .fetch_one(&mut *tx)
        .await?;

        if force_rollback {
            tx.rollback().await?;
            return Err(AppError::rollback()
                .with_details(format!("ROLLBACK controlado tras INSERT id={}.", prescription_id)));
        }

        if simulate_unexpected {
            tx.rollback().await?;
            return Err(AppError::internal(
                "Ocurrió un error inesperado; la operación no se completó.",
            )
            .with_details("Fallo de programación simulado después del INSERT."));
        }

        tx.commit().await?;
        self.notify("PRESCRIPTION_CREATED");
        info!(prescription_id, "prescripción confirmada");
        Ok(prescription_id)
    }

    pub async fn get_by_id(
        &self,
        pool: &PgPool,
        prescription_id: i32,
    ) -> ApiResult<PrescriptionResponse> {
        PrescriptionRepo::get_by_id(pool, prescription_id)
            .await?
            .ok_or_else(|| AppError::not_found("Prescripción", prescription_id))
    }

    pub async fn update(
        &self,
        pool: &PgPool,
        prescription_id: i32,
        dto: &UpdatePrescriptionDto,
    ) -> ApiResult<PrescriptionResponse> {
        let updated = PrescriptionRepo::update(pool, prescription_id, dto)
            .await?
            .ok_or_else(|| AppError::not_found("Prescripción", prescription_id))?;

        self.notify("PRESCRIPTION_UPDATED");
        Ok(updated)
    }

    pub async fn delete(&self, pool: &PgPool, prescription_id: i32) -> ApiResult<()> {
        if !PrescriptionRepo::delete(pool, prescription_id).await? {
            return Err(AppError::not_found("Prescripción", prescription_id));
        }

        self.notify("PRESCRIPTION_DELETED");
        Ok(())
    }
}
