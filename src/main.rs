use axum::{
    routing::{delete, get, post, put},
    Router,
};
use dotenvy::dotenv;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use std::{env, str::FromStr, sync::Arc};
use tower_http::services::ServeDir;
use tracing_subscriber;

// Importa los módulos necesarios. Asegúrate de que mod.rs en cada carpeta los tenga declarados.
mod adapters;
mod circuit_breaker;
mod handlers;
mod models;
mod observers;
mod repositories;
mod services;
mod state;

use crate::adapters::external_pharmacy::ExternalPharmacyAdapter;
use crate::circuit_breaker::CircuitBreaker;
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

#[tokio::main]
async fn main() {
    dotenv().ok();
    tracing_subscriber::fmt::init();

    let db_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let db_url_clean = db_url.split('?').next().unwrap_or(&db_url);

    // Configura el locale de los mensajes a 'C' para evitar el panic de UTF-8 en Windows
    let options = PgConnectOptions::from_str(db_url_clean)
        .expect("Invalid DATABASE_URL")
        .options([("lc_messages", "C")]);

    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .expect("Failed to connect to Postgres");

    let observers: Vec<Box<dyn Observer>> = vec![Box::new(LogObserver), Box::new(AuditObserver)];
    let service = Arc::new(PrescriptionService::new(observers));
    let app_state = AppState {
        pool,
        service: service.clone(),
        proxy: Arc::new(PrescriptionServiceProxy::new(service)),
        circuit: Arc::new(CircuitBreaker::new(ExternalPharmacyAdapter::new())),
    };

    let app = Router::new()
        .route("/prescriptions", post(create_prescription))
        .route(
            "/prescriptions/concurrent",
            post(create_prescriptions_concurrent),
        )
        .route(
            "/prescriptions/availability/:medication_id",
            get(check_availability),
        )
        .route("/prescriptions", get(get_prescriptions))
        .route("/prescriptions/:id", get(get_prescription))
        .route("/prescriptions/:id", put(update_prescription))
        .route("/prescriptions/:id", delete(delete_prescription))
        .route("/patients", get(get_patients))
        .route("/medications", get(get_medications))
        .with_state(app_state)
        .fallback_service(ServeDir::new("static"));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000")
        .await
        .unwrap();
    println!("Server running on port 3000");
    axum::serve(listener, app).await.unwrap();
}
