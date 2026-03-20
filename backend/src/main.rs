use axum::{
    routing::{get, post},
    Json, Router,
};
use serde::Serialize;
use sqlx::sqlite::SqliteConnectOptions;
use sqlx::SqlitePool;
use std::str::FromStr;
use tower_http::cors::CorsLayer;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod auth;
mod error;
mod models;
mod patients;
mod symptoms;

use auth::{login, register};
use patients::{create_patient, link_caregiver_to_patient, list_patients};
use symptoms::{create_symptom_log, list_symptom_logs, list_symptom_logs_for_patient};

#[derive(Serialize)]
struct HealthResponse {
    status: &'static str,
    version: &'static str,
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        version: env!("CARGO_PKG_VERSION"),
    })
}

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "lchadd_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let connect_opts = SqliteConnectOptions::from_str("sqlite://lchadd.db")
        .expect("invalid database URL")
        .create_if_missing(true);

    let pool = SqlitePool::connect_with(connect_opts)
        .await
        .expect("failed to connect to database");

    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("failed to run database migrations");

    tracing::info!("database migrations complete");

    let app = Router::new()
        .route("/health", get(health))
        // Auth (unauthenticated)
        .route("/auth/register", post(register))
        .route("/auth/login", post(login))
        // Patients (JWT required)
        .route("/patients", post(create_patient).get(list_patients))
        .route("/patients/:id/caregivers", post(link_caregiver_to_patient))
        // Symptoms (JWT required)
        .route("/symptoms", post(create_symptom_log).get(list_symptom_logs))
        .route("/patients/:id/symptoms", get(list_symptom_logs_for_patient))
        .with_state(pool)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    tracing::info!("listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();
}
