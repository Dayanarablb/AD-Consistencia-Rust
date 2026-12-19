use std::{
    collections::HashMap,
    sync::Arc,
    time::{Duration, Instant},
};

use axum::{
    extract::{Query, Request, State},
    http::{header::HeaderValue, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};
use serde::Deserialize;
use serde_json::json;
use sqlx::error::ErrorKind;
use tokio::sync::Mutex;
use tracing::{error, info, warn};
use uuid::Uuid;

#[derive(Debug, Clone)]
pub struct RequestId(pub String);

impl RequestId {
    pub fn new() -> Self {
        Self(Uuid::new_v4().to_string())
    }
}

#[derive(Debug, Clone)]
pub struct AppError {
    pub status: StatusCode,
    pub code: &'static str,
    pub message: String,
    pub details: Option<String>,
    pub request_id: Option<String>,
}

impl AppError {
    fn new(status: StatusCode, code: &'static str, message: impl Into<String>) -> Self {
        Self {
            status,
            code,
            message: message.into(),
            details: None,
            request_id: None,
        }
    }

    pub fn validation(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_REQUEST, "VALIDATION_ERROR", message)
    }

    pub fn unauthorized(message: impl Into<String>) -> Self {
        Self::new(StatusCode::UNAUTHORIZED, "UNAUTHORIZED", message)
    }

    pub fn forbidden(message: impl Into<String>) -> Self {
        Self::new(StatusCode::FORBIDDEN, "FORBIDDEN", message)
    }

    pub fn not_found(resource: &str, id: i32) -> Self {
        Self::new(
            StatusCode::NOT_FOUND,
            "NOT_FOUND",
            format!("{} {} no encontrado.", resource, id),
        )
    }

    pub fn conflict(message: impl Into<String>) -> Self {
        Self::new(StatusCode::CONFLICT, "BUSINESS_CONFLICT", message)
    }

    pub fn rate_limited() -> Self {
        Self::new(
            StatusCode::TOO_MANY_REQUESTS,
            "RATE_LIMITED",
            "Límite de solicitudes excedido. Intente nuevamente más tarde.",
        )
    }

    pub fn internal(message: impl Into<String>) -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "INTERNAL_ERROR",
            message,
        )
    }

    pub fn rollback() -> Self {
        Self::new(
            StatusCode::INTERNAL_SERVER_ERROR,
            "TRANSACTION_ROLLBACK",
            "La operación fue revertida; no se guardaron cambios.",
        )
    }

    pub fn bad_gateway(message: impl Into<String>) -> Self {
        Self::new(StatusCode::BAD_GATEWAY, "UPSTREAM_INVALID_RESPONSE", message)
    }

    pub fn service_unavailable(message: impl Into<String>) -> Self {
        Self::new(StatusCode::SERVICE_UNAVAILABLE, "SERVICE_UNAVAILABLE", message)
    }

    pub fn gateway_timeout(message: impl Into<String>) -> Self {
        Self::new(StatusCode::GATEWAY_TIMEOUT, "UPSTREAM_TIMEOUT", message)
    }

    pub fn database_unavailable(details: impl Into<String>) -> Self {
        Self::new(
            StatusCode::SERVICE_UNAVAILABLE,
            "DATABASE_UNAVAILABLE",
            "La base de datos no está disponible temporalmente.",
        )
        .with_details(details)
    }

    pub fn with_details(mut self, details: impl Into<String>) -> Self {
        self.details = Some(details.into());
        self
    }

    pub fn with_request_id(mut self, request_id: &RequestId) -> Self {
        self.request_id = Some(request_id.0.clone());

        match &self.details {
            Some(details) => error!(
                request_id = %request_id.0,
                operation = self.code,
                status = %self.status,
                error_type = self.code,
                details = %details,
                "fallo registrado"
            ),
            None => warn!(
                request_id = %request_id.0,
                operation = self.code,
                status = %self.status,
                error_type = self.code,
                "fallo registrado"
            ),
        }

        self
    }
}

impl From<sqlx::Error> for AppError {
    fn from(error: sqlx::Error) -> Self {
        let details = error.to_string();

        match error {
            sqlx::Error::RowNotFound => {
                Self::not_found("Recurso", 0).with_details("La consulta no devolvió filas.")
            }
            sqlx::Error::Database(database_error) => match database_error.kind() {
                ErrorKind::UniqueViolation => Self::conflict(
                    "Ya existe un registro con la combinación indicada de paciente y medicamento.",
                )
                .with_details(details),
                ErrorKind::ForeignKeyViolation => Self::validation(
                    "La referencia indicada no existe: verifique paciente, medicamento, prescriptor o farmacia.",
                )
                .with_details(details),
                ErrorKind::NotNullViolation | ErrorKind::CheckViolation => Self::validation(
                    "Los datos enviados no cumplen las restricciones de la base de datos.",
                )
                .with_details(details),
                _ => Self::internal("No fue posible completar la operación.").with_details(details),
            },
            sqlx::Error::PoolTimedOut
            | sqlx::Error::Io(_)
            | sqlx::Error::Tls(_)
            | sqlx::Error::Protocol(_) => Self::database_unavailable(details),
            _ => Self::internal("No fue posible completar la operación.").with_details(details),
        }
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let request_id = self
            .request_id
            .clone()
            .unwrap_or_else(|| "unknown".to_string());
        let body = json!({
            "status": self.status.as_u16(),
            "code": self.code,
            "message": self.message,
            "requestId": request_id,
        });

        (self.status, Json(body)).into_response()
    }
}

pub type ApiResult<T> = Result<T, AppError>;

pub trait WithRequestId<T> {
    fn with_request_id(self, request_id: &RequestId) -> ApiResult<T>;
}

impl<T> WithRequestId<T> for ApiResult<T> {
    fn with_request_id(self, request_id: &RequestId) -> ApiResult<T> {
        self.map_err(|error| error.with_request_id(request_id))
    }
}

pub async fn request_id_middleware(mut request: Request, next: Next) -> Response {
    let request_id = RequestId::new();
    let operation = format!("{} {}", request.method(), request.uri().path());
    request.extensions_mut().insert(request_id.clone());

    let started_at = Instant::now();
    let mut response = next.run(request).await;
    let elapsed_ms = started_at.elapsed().as_millis();

    if let Ok(value) = HeaderValue::from_str(&request_id.0) {
        response.headers_mut().insert("x-request-id", value);
    }

    if response.status().is_server_error() {
        error!(
            request_id = %request_id.0,
            operation = %operation,
            status = %response.status(),
            elapsed_ms = elapsed_ms,
            "solicitud finalizada con error interno"
        );
    } else if response.status().is_client_error() {
        warn!(
            request_id = %request_id.0,
            operation = %operation,
            status = %response.status(),
            elapsed_ms = elapsed_ms,
            "solicitud rechazada"
        );
    } else {
        info!(
            request_id = %request_id.0,
            operation = %operation,
            status = %response.status(),
            elapsed_ms = elapsed_ms,
            "solicitud completada"
        );
    }

    response
}

#[derive(Clone)]
pub struct RateLimiter {
    hits: Arc<Mutex<HashMap<String, (Instant, u32)>>>,
    max_requests: u32,
    window: Duration,
}

impl RateLimiter {
    pub fn new(max_requests: u32, window: Duration) -> Self {
        Self {
            hits: Arc::new(Mutex::new(HashMap::new())),
            max_requests,
            window,
        }
    }

    pub async fn allow(&self, key: &str) -> bool {
        let mut hits = self.hits.lock().await;
        let now = Instant::now();
        let entry = hits
            .entry(key.to_string())
            .or_insert((now, 0));

        if now.duration_since(entry.0) >= self.window {
            *entry = (now, 0);
        }

        if entry.1 >= self.max_requests {
            return false;
        }

        entry.1 += 1;
        true
    }
}

#[derive(Debug, Deserialize)]
struct RateLimitQuery {
    rate_limit_test: Option<bool>,
}

pub async fn rate_limit_middleware(
    State(limiter): State<Arc<RateLimiter>>,
    request: Request,
    next: Next,
) -> Response {
    let request_id = request
        .extensions()
        .get::<RequestId>()
        .cloned()
        .unwrap_or_else(RequestId::new);

    let query = Query::<RateLimitQuery>::try_from_uri(request.uri());
    let forced = query
        .ok()
        .and_then(|query| query.0.rate_limit_test)
        .unwrap_or(false);

    let key = request
        .headers()
        .get("x-api-key")
        .and_then(|value| value.to_str().ok())
        .unwrap_or("anonymous")
        .to_string();

    if forced || !limiter.allow(&key).await {
        let mut error = if forced {
            AppError::rate_limited()
                .with_details("Escenario forzado mediante rate_limit_test=true.")
        } else {
            AppError::rate_limited().with_details("Se superó el máximo de solicitudes por ventana.")
        };
        error = error.with_request_id(&request_id);
        let mut response = error.into_response();
        response
            .headers_mut()
            .insert("retry-after", HeaderValue::from_static("60"));
        return response;
    }

    next.run(request).await
}
