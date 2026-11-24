use sqlx::PgPool;

use crate::models::Medication;

pub struct MedicationRepo;

impl MedicationRepo {
    pub async fn get_all(pool: &PgPool) -> Result<Vec<Medication>, sqlx::Error> {
        sqlx::query_as::<_, Medication>(
            r#"
            SELECT medication_id, generic_name, brand_name, strength, dosage_form, drug_class
            FROM medications
            ORDER BY medication_id
            "#,
        )
        .fetch_all(pool)
        .await
    }
}
