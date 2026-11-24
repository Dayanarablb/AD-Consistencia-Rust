use serde::{Serialize, Deserialize};
use sqlx::FromRow;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Prescriber {
    pub prescriber_id: i32,
    pub first_name: String,
    pub last_name: String,
    pub specialty: Option<String>,
    pub npi: Option<String>,
}

