use tracing::info;

use crate::observers::Observer;

pub struct LogObserver;

impl Observer for LogObserver {
    fn update(&self, event: &str) {
        info!("[OBSERVER] evento recibido: {}", event);
    }
}
