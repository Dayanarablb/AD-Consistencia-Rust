use sqlx::{PgPool, Postgres, Transaction};

use crate::errors::ApiResult;
use crate::models::{PrescriptionResponse, UpdatePrescriptionDto};
use crate::errors::AppError;

pub struct PrescriptionRepo;

impl PrescriptionRepo {
    pub async fn get_all(pool: &PgPool) -> Result<Vec<PrescriptionResponse>, sqlx::Error> {
        sqlx::query_as::<_, PrescriptionResponse>(
            r#"
            SELECT
                pr.prescription_id,
                pr.patient_id,
                pr.medication_id,
                CONCAT_WS(' ', p.first_name, p.last_name) AS patient_name,
                m.generic_name AS medication_name,
                pr.directions,
                pr.quantity,
                pr.prescriber_id,
                pr.pharmacy_id,
                pr.fill_date,
                pr.days_supply,
                pr.refills_remaining
            FROM prescriptions pr
            JOIN patients p ON p.patient_id = pr.patient_id
            JOIN medications m ON m.medication_id = pr.medication_id
            ORDER BY pr.prescription_id
            "#,
        )
        .fetch_all(pool)
        .await
    }

    pub async fn get_by_id(
        pool: &PgPool,
        prescription_id: i32,
    ) -> Result<Option<PrescriptionResponse>, sqlx::Error> {
        sqlx::query_as::<_, PrescriptionResponse>(
            r#"
            SELECT
                pr.prescription_id,
                pr.patient_id,
                pr.medication_id,
                CONCAT_WS(' ', p.first_name, p.last_name) AS patient_name,
                m.generic_name AS medication_name,
                pr.directions,
                pr.quantity,
                pr.prescriber_id,
                pr.pharmacy_id,
                pr.fill_date,
                pr.days_supply,
                pr.refills_remaining
            FROM prescriptions pr
            JOIN patients p ON p.patient_id = pr.patient_id
            JOIN medications m ON m.medication_id = pr.medication_id
            WHERE pr.prescription_id = $1
            "#,
        )
        .bind(prescription_id)
        .fetch_optional(pool)
        .await
    }

    pub async fn update(
        pool: &PgPool,
        prescription_id: i32,
        dto: &UpdatePrescriptionDto,
    ) -> Result<Option<PrescriptionResponse>, sqlx::Error> {
        let result = sqlx::query(
            r#"
            UPDATE prescriptions
            SET directions = COALESCE($2, directions),
                quantity = COALESCE($3, quantity),
                prescriber_id = COALESCE($4, prescriber_id),
                pharmacy_id = COALESCE($5, pharmacy_id),
                fill_date = COALESCE($6, fill_date),
                days_supply = COALESCE($7, days_supply),
                refills_remaining = COALESCE($8, refills_remaining)
            WHERE prescription_id = $1
            "#,
        )
        .bind(prescription_id)
        .bind(&dto.directions)
        .bind(dto.quantity)
        .bind(dto.prescriber_id)
        .bind(dto.pharmacy_id)
        .bind(dto.fill_date)
        .bind(dto.days_supply)
        .bind(dto.refills_remaining)
        .execute(pool)
        .await?;

        if result.rows_affected() == 0 {
            return Ok(None);
        }

        Self::get_by_id(pool, prescription_id).await
    }

    pub async fn delete(pool: &PgPool, prescription_id: i32) -> Result<bool, sqlx::Error> {
        let result = sqlx::query("DELETE FROM prescriptions WHERE prescription_id = $1")
            .bind(prescription_id)
            .execute(pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn lock_and_check_duplicate(
        tx: &mut Transaction<'_, Postgres>,
        patient_id: i32,
        medication_id: i32,
    ) -> ApiResult<bool> {
        sqlx::query_scalar::<_, i32>(
            "SELECT patient_id FROM patients WHERE patient_id = $1 FOR UPDATE",
        )
        .bind(patient_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|error| match error {
            sqlx::Error::RowNotFound => {
                AppError::validation("El paciente indicado no existe.")
            }
            other => AppError::from(other),
        })?;

        sqlx::query_scalar::<_, i32>(
            "SELECT medication_id FROM medications WHERE medication_id = $1 FOR UPDATE",
        )
        .bind(medication_id)
        .fetch_one(&mut **tx)
        .await
        .map_err(|error| match error {
            sqlx::Error::RowNotFound => {
                AppError::validation("El medicamento indicado no existe.")
            }
            other => AppError::from(other),
        })?;

        let existing: Option<i32> = sqlx::query_scalar(
            "SELECT prescription_id FROM prescriptions WHERE patient_id = $1 AND medication_id = $2 LIMIT 1",
        )
        .bind(patient_id)
        .bind(medication_id)
        .fetch_optional(&mut **tx)
        .await?;

        Ok(existing.is_some())
    }
}
