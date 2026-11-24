use serde::{Serialize, Deserialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Medication {
    pub medication_id: i32,
    pub generic_name: String,
    pub brand_name: Option<String>,
    pub strength: Option<String>,
    pub dosage_form: Option<String>,
    pub drug_class: Option<String>,
}

