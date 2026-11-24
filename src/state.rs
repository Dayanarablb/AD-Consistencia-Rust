use std::sync::Arc;

use sqlx::PgPool;

use crate::adapters::external_pharmacy::ExternalPharmacyAdapter;
use crate::circuit_breaker::CircuitBreaker;
use crate::services::prescription_proxy::PrescriptionServiceProxy;
use crate::services::prescription_service::PrescriptionService;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub service: Arc<PrescriptionService>,
    pub proxy: Arc<PrescriptionServiceProxy>,
    pub circuit: Arc<CircuitBreaker<ExternalPharmacyAdapter>>,
}
