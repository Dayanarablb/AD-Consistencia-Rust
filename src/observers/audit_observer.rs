use chrono::Utc;
use tracing::info;

use crate::observers::Observer;

pub struct AuditObserver;

impl Observer for AuditObserver {
    fn update(&self, event: &str) {
        let timestamp = Utc::now().format("%Y-%m-%d %H:%M:%S%.3f UTC");
        info!("[AUDIT] {} registrado a las {}", event, timestamp);
    }
}
