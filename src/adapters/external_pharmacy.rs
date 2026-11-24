use std::future::Future;
use std::sync::atomic::{AtomicUsize, Ordering};

use tokio::time::{sleep, Duration};

pub trait ExternalPharmacyService: Send + Sync {
    fn check_availability(
        &self,
        medication_id: i32,
    ) -> impl Future<Output = Result<bool, String>> + Send;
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
    ) -> impl Future<Output = Result<bool, String>> + Send {
        async move {
            sleep(Duration::from_secs(1)).await;
            let attempt = self.attempts.fetch_add(1, Ordering::SeqCst) + 1;

            if attempt <= 3 {
                return Err(format!(
                    "Servicio externo no disponible (intento {})",
                    attempt
                ));
            }

            Ok(medication_id > 0)
        }
    }
}
