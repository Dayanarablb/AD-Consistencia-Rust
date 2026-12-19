use std::{env, str::FromStr, sync::Arc, time::Duration};

use axum::{
    middleware::{from_fn, from_fn_with_state},
    routing::{get, post, put, delete},
    Router,
};
use dotenvy::dotenv;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tower_http::services::ServeDir;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod adapters;
mod auth;
mod circuit_breaker;
mod config;
mod errors;
mod handlers;
mod models;
mod observers;
mod repositories;
mod services;
mod state;

use crate::adapters::external_pharmacy::ExternalPharmacyAdapter;
use crate::auth::middleware::{require_admin, require_auth};
use crate::circuit_breaker::CircuitBreaker;
use crate::config::AppConfig;
use crate::errors::{rate_limit_middleware, request_id_middleware, RateLimiter};
use crate::handlers::availability_handler::check_availability;
use crate::handlers::medication_handler::get_medications;
use crate::handlers::patient_handler::get_patients;
use crate::handlers::prescription_handler::{
    create_prescription, create_prescriptions_concurrent, delete_prescription, get_prescription,
    get_prescriptions, update_prescription,
};
use crate::observers::{AuditObserver, LogObserver, Observer};
use crate::services::prescription_proxy::PrescriptionServiceProxy;
use crate::services::prescription_service::PrescriptionService;
use crate::state::AppState;
use crate::repositories::user_repo::UserRepo;

#[tokio::main]
async fn main() {
    dotenv().ok();
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = Arc::new(AppConfig::from_env().expect("Invalid configuration"));

    let db_url_clean = config.database_url.split('?').next().unwrap_or(&config.database_url);
    let options = PgConnectOptions::from_str(db_url_clean)
        .expect("Invalid DATABASE_URL")
        .options([("lc_messages", "C")]);

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .acquire_timeout(Duration::from_secs(3))
        .connect_with(options)
        .await
        .expect("Failed to connect to Postgres");

    // Initialize auth tables (users, oauth_states)
    UserRepo::init(&pool).await.expect("Failed to initialize auth tables");

    let observers: Vec<Box<dyn Observer>> = vec![Box::new(LogObserver), Box::new(AuditObserver)];
    let service = Arc::new(PrescriptionService::new(observers));
    let app_state = AppState {
        pool,
        service: service.clone(),
        proxy: Arc::new(PrescriptionServiceProxy::new(service)),
        circuit: Arc::new(CircuitBreaker::new(ExternalPharmacyAdapter::new())),
        rate_limiter: Arc::new(RateLimiter::new(60, Duration::from_secs(60))),
        config: config.clone(),
        jwks_cache: crate::auth::auth0::JwksCache::new(),
    };

    // Public auth routes
    let auth_routes = Router::new()
        .route("/auth/register", post(auth::handlers::register_local))
        .route("/auth/login", post(auth::handlers::login_local))
        .route("/auth/logout", post(auth::handlers::logout))
        .route("/auth/me", get(auth::handlers::me))
        .route("/auth/google/login", get(auth::google::google_login))
        .route("/auth/google/callback", get(auth::google::google_callback))
        .route("/auth/github/login", get(auth::github::github_login))
        .route("/auth/github/callback", get(auth::github::github_callback))
        .route("/auth/auth0/login", get(auth::handlers::auth0_login))
        .route("/auth/auth0/callback", get(auth::handlers::auth0_callback))
        .route("/auth/token/inspect", post(auth::handlers::inspect_token));

    // Protected API (any authenticated user) - read endpoints
    let protected_read = Router::new()
        .route("/prescriptions", get(get_prescriptions))
        .route("/prescriptions/:id", get(get_prescription))
        .route("/patients", get(get_patients))
        .route("/medications", get(get_medications))
        .route("/prescriptions/availability/:medication_id", get(check_availability))
        // Protected resource #1 (explicit): authenticated profile/resource
        .route("/api/profile", get(handlers::protected_handler::profile))
        // Protected resource #2 (explicit): admin-only report
        .route("/api/admin/report", get(handlers::protected_handler::admin_report));

    // Protected API (admin only) - write endpoints
    let protected_write = Router::new()
        .route("/prescriptions", post(create_prescription))
        .route("/prescriptions/concurrent", post(create_prescriptions_concurrent))
        .route("/prescriptions/:id", put(update_prescription))
        .route("/prescriptions/:id", delete(delete_prescription))
        .route_layer(from_fn(require_admin));

    let app = Router::new()
        .merge(auth_routes)
        .merge(protected_read)
        .merge(protected_write)
        .with_state(app_state.clone())
        .layer(from_fn_with_state(app_state.clone(), require_auth))
        .layer(from_fn_with_state(app_state.rate_limiter.clone(), rate_limit_middleware))
        .layer(from_fn(request_id_middleware))
        .fallback_service(ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind(&config.bind_address).await.unwrap();
    println!("Server running on {}", config.bind_address);
    axum::serve(listener, app).await.unwrap();
}
