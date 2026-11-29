mod auth;
mod config;
mod products;
mod suppliers;

use axum::{
    Router,
    routing::{get, patch, post},
};
use sqlx::postgres::PgPoolOptions;
use std::time::Duration;

async fn health() -> &'static str {
    "ok"
}

async fn readiness(
    axum::extract::State(db): axum::extract::State<sqlx::PgPool>,
) -> Result<&'static str, axum::http::StatusCode> {
    sqlx::query("SELECT 1")
        .execute(&db)
        .await
        .map(|_| "ready")
        .map_err(|_| axum::http::StatusCode::SERVICE_UNAVAILABLE)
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

    sqlx::migrate!("./../../migrations").run(&db).await?;
    auth::bootstrap_owner_if_configured(&db).await?;

    let app = Router::new()
        .route("/health", get(health))
        .route("/ready", get(readiness))
        .route("/api/v1/auth/login", post(auth::login))
        .route("/api/v1/auth/logout", post(auth::logout))
        .route(
            "/api/v1/suppliers",
            get(suppliers::list_suppliers).post(suppliers::create_supplier),
        )
        .route(
            "/api/v1/suppliers/{supplier_id}",
            patch(suppliers::update_supplier),
        )
        .route(
            "/api/v1/suppliers/{supplier_id}/archive",
            post(suppliers::archive_supplier),
        )
        .route(
            "/api/v1/products",
            get(products::list_products).post(products::create_product),
        )
        .route(
            "/api/v1/products/{product_id}/variants",
            get(products::list_variants).post(products::create_variant),
        )
        .route(
            "/api/v1/products/{product_id}",
            patch(products::update_product),
        )
        .route(
            "/api/v1/products/{product_id}/archive",
            post(products::archive_product),
        )
        .route(
            "/api/v1/products/{product_id}/variants/{variant_id}",
            patch(products::update_variant),
        )
        .route(
            "/api/v1/products/{product_id}/variants/{variant_id}/archive",
            post(products::archive_variant),
        )
        .with_state(db);

    let listener = tokio::net::TcpListener::bind(config.bind_addr).await?;
    tracing::info!(
        address = %config.bind_addr,
        timezone = %config.timezone,
        "inventory API listening"
    );
    axum::serve(listener, app).await?;
    Ok(())
}
