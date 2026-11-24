use serde::{Serialize, Deserialize};
use sqlx::FromRow;
use chrono::NaiveDate;

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Pharmacy {
    pub pharmacy_id: i32,
    pub pharmacy_name: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Prescription {
    pub prescription_id: i32,
    pub patient_id: i32,
    pub medication_id: i32,
    pub directions: Option<String>,
    pub quantity: Option<i32>,
    pub prescriber_id: Option<i32>,
    pub pharmacy_id: Option<i32>,
    pub fill_date: Option<NaiveDate>,
    pub days_supply: Option<i32>,
    pub refills_remaining: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct PrescriptionResponse {
    pub prescription_id: i32,
    pub patient_id: i32,
    pub medication_id: i32,
    pub patient_name: Option<String>,
    pub medication_name: String,
    pub directions: Option<String>,
    pub quantity: Option<i32>,
    pub prescriber_id: Option<i32>,
    pub pharmacy_id: Option<i32>,
    pub fill_date: Option<NaiveDate>,
    pub days_supply: Option<i32>,
    pub refills_remaining: Option<i32>,
}


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreatePrescriptionDto {
    pub patient_id: i32,
    pub medication_id: i32,
    pub directions: Option<String>,
    pub quantity: Option<i32>,
    pub prescriber_id: Option<i32>,
    pub pharmacy_id: Option<i32>,
    pub fill_date: Option<NaiveDate>,
    pub days_supply: Option<i32>,
    pub refills_remaining: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdatePrescriptionDto {
    pub directions: Option<String>,
    pub quantity: Option<i32>,
    pub prescriber_id: Option<i32>,
    pub pharmacy_id: Option<i32>,
    pub fill_date: Option<NaiveDate>,
    pub days_supply: Option<i32>,
    pub refills_remaining: Option<i32>,
}


