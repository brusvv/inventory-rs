mod config;

use axum::{Json, Router, routing::get};
use serde::Serialize;
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

#[derive(Serialize)]
struct Health {
    status: &'static str,
    service: &'static str,
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok",
        service: "inventory-api",
    })
}

#[derive(Clone)]
struct AppState {
    db: sqlx::PgPool,
}

async fn readiness(
    axum::extract::State(state): axum::extract::State<AppState>,
) -> Result<Json<Health>, (axum::http::StatusCode, Json<Health>)> {
    match sqlx::query("SELECT 1").execute(&state.db).await {
        Ok(_) => Ok(Json(Health {
            status: "ready",
            service: "inventory-api",
        })),
        Err(_) => Err((
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            Json(Health {
                status: "not_ready",
                service: "inventory-api",
            }),
        )),
    }
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = config::Config::from_env()?;

    tracing_subscriber::fmt()
        .with_env_filter(config.log_level.clone())
        .json()
        .init();

    let db = PgPoolOptions::new()
        .max_connections(10)
        .acquire_timeout(Duration::from_secs(5))
        .connect(&config.database_url)
        .await?;

    let state = AppState { db };
    let app = Router::new()
        .route("/health", get(health))
        .route("/ready", get(readiness))
        .with_state(state);

    let listener = tokio::net::TcpListener::bind(config.bind_addr).await?;
    tracing::info!(
        address = %config.bind_addr,
        timezone = %config.timezone,
        "inventory API listening"
    );
    axum::serve(listener, app).await?;
    Ok(())
}
