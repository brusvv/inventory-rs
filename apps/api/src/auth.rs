use std::env;

use anyhow::{anyhow, bail};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, StatusCode},
};
use chrono::{Duration, Utc};
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::PgPool;
use uuid::Uuid;

use crate::products::ApiError;

const SESSION_DAYS: i64 = 30;
const BOOTSTRAP_LOCK_KEY: i64 = 8_294_117_205;

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    email: String,
    password: String,
}

#[derive(Debug, Serialize)]
pub struct LoginResponse {
    access_token: String,
    token_type: &'static str,
    expires_at: chrono::DateTime<Utc>,
    user: UserInfo,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    id: Uuid,
    email: String,
    display_name: String,
}

pub async fn bootstrap_owner_if_configured(db: &PgPool) -> anyhow::Result<()> {
    let email = env::var("BOOTSTRAP_ADMIN_EMAIL").ok();
    let password = env::var("BOOTSTRAP_ADMIN_PASSWORD").ok();

    let (email, password) = match (email, password) {
        (Some(email), Some(password)) => (email, password),
        (None, None) => {
            tracing::info!("owner bootstrap skipped; no bootstrap credentials configured");
            return Ok(());
        }
        _ => {
            bail!("BOOTSTRAP_ADMIN_EMAIL and BOOTSTRAP_ADMIN_PASSWORD must be configured together")
        }
    };

    let email = email.trim().to_ascii_lowercase();
    if email.is_empty() || !email.contains('@') {
        bail!("BOOTSTRAP_ADMIN_EMAIL must be a valid email address");
    }
    if password.len() < 12 {
        bail!("BOOTSTRAP_ADMIN_PASSWORD must contain at least 12 characters");
    }

    let mut tx = db.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock($1)")
        .bind(BOOTSTRAP_LOCK_KEY)
        .execute(&mut *tx)
        .await?;

    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&mut *tx)
        .await?;

    if user_count == 0 {
        let salt = SaltString::generate(&mut OsRng);
        let password_hash = Argon2::default()
            .hash_password(password.as_bytes(), &salt)
            .map_err(|error| anyhow!("failed to hash bootstrap administrator password: {error}"))?
            .to_string();

        let user_id: Uuid = sqlx::query_scalar(
            "INSERT INTO users (email, display_name, password_hash, status)
             VALUES ($1, $2, $3, 'active')
             RETURNING id",
        )
        .bind(&email)
        .bind("Owner")
        .bind(password_hash)
        .fetch_one(&mut *tx)
        .await?;

        let role_id: Uuid = sqlx::query_scalar("SELECT id FROM roles WHERE code = 'owner'")
            .fetch_one(&mut *tx)
            .await?;

        sqlx::query("INSERT INTO user_roles (user_id, role_id) VALUES ($1, $2)")
            .bind(user_id)
            .bind(role_id)
            .execute(&mut *tx)
            .await?;

        tracing::info!(user_id = %user_id, "bootstrap owner created");
    } else {
        tracing::info!("owner bootstrap skipped; users already exist");
    }

    tx.commit().await?;
    Ok(())
}

pub async fn login(
    State(db): State<PgPool>,
    Json(input): Json<LoginRequest>,
) -> Result<Json<LoginResponse>, ApiError> {
    let email = input.email.trim().to_ascii_lowercase();
    let row = sqlx::query_as::<_, (Uuid, String, String, String)>(
        "SELECT id, email, display_name, password_hash
         FROM users
         WHERE email = $1 AND status = 'active'",
    )
    .bind(email)
    .fetch_optional(&db)
    .await
    .map_err(|_| ApiError::internal())?
    .ok_or_else(ApiError::unauthorized)?;

    let parsed_hash = PasswordHash::new(&row.3).map_err(|_| ApiError::internal())?;
    if Argon2::default()
        .verify_password(input.password.as_bytes(), &parsed_hash)
        .is_err()
    {
        return Err(ApiError::unauthorized());
    }

    let mut token_bytes = [0_u8; 32];
    rand::rngs::OsRng.fill_bytes(&mut token_bytes);
    let token = hex::encode(token_bytes);
    let token_hash = hash_token(&token);
    let expires_at = Utc::now() + Duration::days(SESSION_DAYS);

    sqlx::query(
        "INSERT INTO sessions (user_id, token_hash, expires_at)
         VALUES ($1, $2, $3)",
    )
    .bind(row.0)
    .bind(token_hash)
    .bind(expires_at)
    .execute(&db)
    .await
    .map_err(|_| ApiError::internal())?;

    Ok(Json(LoginResponse {
        access_token: token,
        token_type: "Bearer",
        expires_at,
        user: UserInfo {
            id: row.0,
            email: row.1,
            display_name: row.2,
        },
    }))
}

pub async fn logout(State(db): State<PgPool>, headers: HeaderMap) -> Result<StatusCode, ApiError> {
    let token = bearer_token(&headers).ok_or_else(ApiError::unauthorized)?;
    sqlx::query(
        "UPDATE sessions
         SET revoked_at = now()
         WHERE token_hash = $1 AND revoked_at IS NULL",
    )
    .bind(hash_token(token))
    .execute(&db)
    .await
    .map_err(|_| ApiError::internal())?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn require_user(db: &PgPool, headers: &HeaderMap) -> Result<Uuid, ApiError> {
    let token = bearer_token(headers).ok_or_else(ApiError::unauthorized)?;
    let user_id = sqlx::query_scalar::<_, Uuid>(
        "SELECT s.user_id
         FROM sessions s
         JOIN users u ON u.id = s.user_id
         WHERE s.token_hash = $1
           AND s.revoked_at IS NULL
           AND s.expires_at > now()
           AND u.status = 'active'",
    )
    .bind(hash_token(token))
    .fetch_optional(db)
    .await
    .map_err(|_| ApiError::internal())?
    .ok_or_else(ApiError::unauthorized)?;
    Ok(user_id)
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(axum::http::header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
        .filter(|token| token.len() >= 32)
}

fn hash_token(token: &str) -> String {
    hex::encode(Sha256::digest(token.as_bytes()))
}
