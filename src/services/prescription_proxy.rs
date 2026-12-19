use chrono::Utc;
use sqlx::PgPool;
use std::sync::Arc;
use tracing::info;

use crate::errors::ApiResult;
use crate::models::CreatePrescriptionDto;
use crate::services::prescription_service::PrescriptionService;

pub struct PrescriptionServiceProxy {
    inner: Arc<PrescriptionService>,
}

impl PrescriptionServiceProxy {
    pub fn new(inner: Arc<PrescriptionService>) -> Self {
        Self { inner }
    }

    pub async fn create_prescription_transactional(
        &self,
        pool: &PgPool,
        dto: &CreatePrescriptionDto,
        simulate_error: bool,
        simulate_unexpected: bool,
        caller: &'static str,
    ) -> ApiResult<i32> {
        let timestamp = Utc::now().format("%Y-%m-%d %H:%M:%S%.3f UTC");
        info!("[{}] Llamada a crear prescripción a las {}", caller, timestamp);

        dto.validate()?;

        self.inner
            .create_prescription_transactional(pool, dto, simulate_error, simulate_unexpected)
            .await
    }
}
