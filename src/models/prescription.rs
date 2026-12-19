use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;

use crate::errors::AppError;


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

const MAX_DIRECTIONS_LEN: usize = 100;
const MAX_QUANTITY: i32 = 9999;
const MAX_DAYS_SUPPLY: i32 = 365;
const MAX_REFILLS: i32 = 12;

fn validate_positive_id(value: i32, field: &str) -> Result<(), AppError> {
    if value <= 0 {
        return Err(AppError::validation(format!(
            "{} debe ser mayor a 0.",
            field
        )));
    }
    Ok(())
}

fn validate_directions(value: &Option<String>) -> Result<(), AppError> {
    if let Some(directions) = value {
        let trimmed = directions.trim();
        if trimmed.is_empty() {
            return Err(AppError::validation(
                "directions no puede estar vacío.".to_string(),
            ));
        }
        if trimmed.len() > MAX_DIRECTIONS_LEN {
            return Err(AppError::validation(format!(
                "directions no puede superar {} caracteres.",
                MAX_DIRECTIONS_LEN
            )));
        }
    }
    Ok(())
}

fn validate_quantity(value: Option<i32>) -> Result<(), AppError> {
    if let Some(quantity) = value {
        if quantity <= 0 || quantity > MAX_QUANTITY {
            return Err(AppError::validation(format!(
                "quantity debe estar entre 1 y {}.",
                MAX_QUANTITY
            )));
        }
    }
    Ok(())
}

fn validate_days_supply(value: Option<i32>) -> Result<(), AppError> {
    if let Some(days) = value {
        if days <= 0 || days > MAX_DAYS_SUPPLY {
            return Err(AppError::validation(format!(
                "days_supply debe estar entre 1 y {}.",
                MAX_DAYS_SUPPLY
            )));
        }
    }
    Ok(())
}

fn validate_refills(value: Option<i32>) -> Result<(), AppError> {
    if let Some(refills) = value {
        if !(0..=MAX_REFILLS).contains(&refills) {
            return Err(AppError::validation(format!(
                "refills_remaining debe estar entre 0 y {}.",
                MAX_REFILLS
            )));
        }
    }
    Ok(())
}

impl CreatePrescriptionDto {
    pub fn validate(&self) -> Result<(), AppError> {
        validate_positive_id(self.patient_id, "patient_id")?;
        validate_positive_id(self.medication_id, "medication_id")?;

        if self.directions.is_none() {
            return Err(AppError::validation("directions es obligatorio."));
        }
        validate_directions(&self.directions)?;

        if self.quantity.is_none() {
            return Err(AppError::validation("quantity es obligatorio."));
        }
        validate_quantity(self.quantity)?;

        if let Some(prescriber_id) = self.prescriber_id {
            validate_positive_id(prescriber_id, "prescriber_id")?;
        } else {
            return Err(AppError::validation("prescriber_id es obligatorio."));
        }

        if let Some(pharmacy_id) = self.pharmacy_id {
            validate_positive_id(pharmacy_id, "pharmacy_id")?;
        } else {
            return Err(AppError::validation("pharmacy_id es obligatorio."));
        }

        if self.fill_date.is_none() {
            return Err(AppError::validation(
                "fill_date es obligatoria y debe tener formato YYYY-MM-DD.",
            ));
        }

        validate_days_supply(self.days_supply)?;
        validate_refills(self.refills_remaining)?;
        Ok(())
    }
}

impl UpdatePrescriptionDto {
    pub fn validate(&self) -> Result<(), AppError> {
        validate_directions(&self.directions)?;
        validate_quantity(self.quantity)?;
        validate_days_supply(self.days_supply)?;
        validate_refills(self.refills_remaining)?;

        if let Some(prescriber_id) = self.prescriber_id {
            validate_positive_id(prescriber_id, "prescriber_id")?;
        }
        if let Some(pharmacy_id) = self.pharmacy_id {
            validate_positive_id(pharmacy_id, "pharmacy_id")?;
        }
        Ok(())
    }
}


