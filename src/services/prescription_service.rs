use anyhow::{anyhow, Result};
use sqlx::PgPool;
use std::fmt;

use crate::models::{CreatePrescriptionDto, PrescriptionResponse, UpdatePrescriptionDto};
use crate::observers::Observer;
use crate::repositories::prescription_repo::PrescriptionRepo;

#[derive(Debug)]
pub enum ServiceError {
    NotFound(i32),
    Database(sqlx::Error),
}

pub type ServiceResult<T> = std::result::Result<T, ServiceError>;

impl fmt::Display for ServiceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ServiceError::NotFound(id) => write!(f, "Prescripción {} no encontrada", id),
            ServiceError::Database(error) => write!(f, "Error de base de datos: {}", error),
        }
    }
}

impl std::error::Error for ServiceError {}

impl From<sqlx::Error> for ServiceError {
    fn from(error: sqlx::Error) -> Self {
        ServiceError::Database(error)
    }
}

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

    pub async fn create_prescription_transactional(
        &self,
        pool: &PgPool,
        dto: &CreatePrescriptionDto,
        force_rollback: bool,
    ) -> Result<i32> {
        let mut tx = pool.begin().await?;

        if PrescriptionRepo::lock_and_check_duplicate(&mut tx, dto.patient_id, dto.medication_id)
            .await?
        {
            tx.rollback().await?;
            return Err(anyhow!(
                "Ya existe una prescripción para el paciente {} y el medicamento {}",
                dto.patient_id,
                dto.medication_id
            ));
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
            return Err(anyhow!("Rollback simulado: prescripción no confirmada"));
        }

        tx.commit().await?;
        self.notify("PRESCRIPTION_CREATED");
        Ok(prescription_id)
    }

    pub async fn get_by_id(
        &self,
        pool: &PgPool,
        prescription_id: i32,
    ) -> ServiceResult<PrescriptionResponse> {
        PrescriptionRepo::get_by_id(pool, prescription_id)
            .await?
            .ok_or(ServiceError::NotFound(prescription_id))
    }

    pub async fn update(
        &self,
        pool: &PgPool,
        prescription_id: i32,
        dto: &UpdatePrescriptionDto,
    ) -> ServiceResult<PrescriptionResponse> {
        let updated = PrescriptionRepo::update(pool, prescription_id, dto)
            .await?
            .ok_or(ServiceError::NotFound(prescription_id))?;

        self.notify("PRESCRIPTION_UPDATED");
        Ok(updated)
    }

    pub async fn delete(&self, pool: &PgPool, prescription_id: i32) -> ServiceResult<()> {
        if !PrescriptionRepo::delete(pool, prescription_id).await? {
            return Err(ServiceError::NotFound(prescription_id));
        }

        self.notify("PRESCRIPTION_DELETED");
        Ok(())
    }
}
