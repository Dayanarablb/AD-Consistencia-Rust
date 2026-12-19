use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::time::{sleep, Duration};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalMode {
    Normal,
    InvalidResponse,
    Timeout,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExternalFailureKind {
    Unavailable,
    InvalidResponse,
    Timeout,
}

#[derive(Debug, Clone)]
pub struct ExternalFailure {
    pub kind: ExternalFailureKind,
    pub message: String,
}

impl ExternalFailure {
    pub fn new(kind: ExternalFailureKind, message: impl Into<String>) -> Self {
        Self {
            kind,
            message: message.into(),
        }
    }
}

pub trait ExternalPharmacyService: Send + Sync {
    fn check_availability(
        &self,
        medication_id: i32,
        mode: ExternalMode,
    ) -> impl Future<Output = Result<bool, ExternalFailure>> + Send;
}

pub struct ExternalPharmacyAdapter {
    attempts: AtomicUsize,
}

impl ExternalPharmacyAdapter {
    pub fn new() -> Self {
        Self {
            attempts: AtomicUsize::new(0),
        }
    }
}

impl Default for ExternalPharmacyAdapter {
    fn default() -> Self {
        Self::new()
    }
}

impl ExternalPharmacyService for ExternalPharmacyAdapter {
    fn check_availability(
        &self,
        medication_id: i32,
        mode: ExternalMode,
    ) -> impl Future<Output = Result<bool, ExternalFailure>> + Send {
        async move {
            match mode {
                ExternalMode::Timeout => {
                    sleep(Duration::from_secs(2)).await;
                    return Err(ExternalFailure::new(
                        ExternalFailureKind::Timeout,
                        "Tiempo de espera agotado al consultar el servicio externo.",
                    ));
                }
                ExternalMode::InvalidResponse => {
                    sleep(Duration::from_millis(200)).await;
                    return Err(ExternalFailure::new(
                        ExternalFailureKind::InvalidResponse,
                        "Respuesta inválida del servicio externo: se esperaba JSON.",
                    ));
                }
                ExternalMode::Normal => {}
            }

            sleep(Duration::from_secs(1)).await;
            let attempt = self.attempts.fetch_add(1, Ordering::SeqCst) + 1;

            if attempt <= 3 {
                return Err(ExternalFailure::new(
                    ExternalFailureKind::Unavailable,
                    format!("Servicio externo no disponible (intento {})", attempt),
                ));
            }

            Ok(medication_id > 0)
        }
    }
}
