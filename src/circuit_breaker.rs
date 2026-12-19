use std::time::{Duration, Instant};

use tokio::sync::Mutex;
use tracing::{info, warn};

use crate::adapters::external_pharmacy::{
    ExternalFailure, ExternalFailureKind, ExternalMode, ExternalPharmacyService,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Closed,
    Open,
    HalfOpen,
}

struct CircuitState {
    state: State,
    failures: u32,
    opened_at: Option<Instant>,
    probing: bool,
}

pub struct CircuitBreaker<T: ExternalPharmacyService> {
    service: T,
    state: Mutex<CircuitState>,
}

impl<T: ExternalPharmacyService> CircuitBreaker<T> {
    pub fn new(service: T) -> Self {
        Self {
            service,
            state: Mutex::new(CircuitState {
                state: State::Closed,
                failures: 0,
                opened_at: None,
                probing: false,
            }),
        }
    }

    pub async fn state_name(&self) -> &'static str {
        match self.state.lock().await.state {
            State::Closed => "CLOSED",
            State::Open => "OPEN",
            State::HalfOpen => "HALF_OPEN",
        }
    }

    pub async fn check_availability(
        &self,
        medication_id: i32,
        mode: ExternalMode,
    ) -> Result<bool, ExternalFailure> {
        let started_at = Instant::now();

        {
            let mut state = self.state.lock().await;

            match state.state {
                State::Open => {
                    let elapsed = state
                        .opened_at
                        .map(|opened_at| started_at.duration_since(opened_at))
                        .unwrap_or(Duration::MAX);

                    if elapsed < Duration::from_secs(10) {
                        return Err(ExternalFailure::new(
                            ExternalFailureKind::Unavailable,
                            "CircuitBreaker OPEN: llamada rechazada sin contactar al adaptador",
                        ));
                    }

                    state.state = State::HalfOpen;
                    state.probing = true;
                }
                State::HalfOpen => {
                    if state.probing {
                        return Err(ExternalFailure::new(
                            ExternalFailureKind::Unavailable,
                            "CircuitBreaker HALF_OPEN: prueba en curso",
                        ));
                    }
                    state.probing = true;
                }
                State::Closed => {}
            }
        }

        let result = self.service.check_availability(medication_id, mode).await;
        let mut state = self.state.lock().await;

        match result {
            Ok(available) => {
                if state.state == State::HalfOpen {
                    info!("CircuitBreaker: HALF_OPEN -> CLOSED");
                    state.state = State::Closed;
                    state.opened_at = None;
                }
                state.probing = false;
                state.failures = 0;
                Ok(available)
            }
            Err(error) => {
                match state.state {
                    State::Closed => {
                        state.failures += 1;
                        if state.failures >= 3 {
                            warn!("CircuitBreaker: CLOSED -> OPEN después de 3 fallos");
                            state.state = State::Open;
                            state.opened_at = Some(started_at);
                        }
                    }
                    State::HalfOpen => {
                        warn!("CircuitBreaker: HALF_OPEN -> OPEN (prueba fallida)");
                        state.state = State::Open;
                        state.opened_at = Some(started_at);
                    }
                    State::Open => {}
                }
                state.probing = false;
                Err(error)
            }
        }
    }
}
