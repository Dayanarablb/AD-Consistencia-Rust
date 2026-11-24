pub mod audit_observer;
pub mod log_observer;

pub use audit_observer::AuditObserver;
pub use log_observer::LogObserver;

pub trait Observer: Send + Sync {
    fn update(&self, event: &str);
}
