use sqlx::PgPool;

use crate::models::Patient;

pub struct PatientRepo;

impl PatientRepo {
    pub async fn get_all(pool: &PgPool) -> Result<Vec<Patient>, sqlx::Error> {
        sqlx::query_as::<_, Patient>(
            r#"
            SELECT patient_id, first_name, last_name, date_of_birth, phone_number, email
            FROM patients
            ORDER BY patient_id
            "#,
        )
        .fetch_all(pool)
        .await
    }
}
