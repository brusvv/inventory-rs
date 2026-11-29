use axum::{
    Json,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub(crate) struct ApiError {
    error: String,
}

impl ApiError {
    fn validation(message: impl Into<String>) -> Self {
        Self {
            error: message.into(),
        }
    }
    fn not_found() -> Self {
        Self {
            error: "not found: active supplier does not exist".to_owned(),
        }
    }
    fn conflict(message: impl Into<String>) -> Self {
        Self {
            error: message.into(),
        }
    }
    fn internal() -> Self {
        Self {
            error: "internal server error".to_owned(),
        }
    }
    fn unauthorized() -> Self {
        Self {
            error: "unauthorized: invalid credentials or session".to_owned(),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let status = if self.error == "internal server error" {
            StatusCode::INTERNAL_SERVER_ERROR
        } else if self.error.starts_with("unauthorized:") {
            StatusCode::UNAUTHORIZED
        } else if self.error.starts_with("not found:") {
            StatusCode::NOT_FOUND
        } else if self.error.starts_with("conflict:") {
            StatusCode::CONFLICT
        } else {
            StatusCode::UNPROCESSABLE_ENTITY
        };
        (status, Json(self)).into_response()
    }
}

#[derive(Debug, Deserialize)]
pub struct CreateSupplierRequest {
    pub name: String,
    pub external_reference: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSupplierRequest {
    pub expected_version: i64,
    pub name: String,
    pub external_reference: Option<String>,
    pub notes: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct ArchiveSupplierRequest {
    pub expected_version: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct SupplierResponse {
    pub id: Uuid,
    pub name: String,
    pub external_reference: Option<String>,
    pub notes: Option<String>,
    pub status: String,
    pub version: i64,
}

pub async fn list_suppliers(
    State(db): State<PgPool>,
    headers: HeaderMap,
) -> Result<Json<Vec<SupplierResponse>>, ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers)
        .await
        .map_err(|_| ApiError::unauthorized())?;
    let rows = sqlx::query_as::<_, SupplierResponse>(
        "SELECT id, name, external_reference, notes, status, version
         FROM suppliers WHERE status = 'active' ORDER BY name, id",
    )
    .fetch_all(&db)
    .await
    .map_err(|_| ApiError::internal())?;
    Ok(Json(rows))
}

pub async fn create_supplier(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Json(input): Json<CreateSupplierRequest>,
) -> Result<(StatusCode, Json<SupplierResponse>), ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await
        .map_err(|_| ApiError::validation("unauthorized: invalid credentials or session"))?;
    let name = input.name.trim().to_owned();
    if name.is_empty() {
        return Err(ApiError::validation("supplier name must not be empty"));
    }
    let row = sqlx::query_as::<_, SupplierResponse>(
        "INSERT INTO suppliers (name, external_reference, notes)
         VALUES ($1, $2, $3)
         RETURNING id, name, external_reference, notes, status, version",
    )
    .bind(name)
    .bind(normalize_optional(input.external_reference))
    .bind(normalize_optional(input.notes))
    .fetch_one(&db)
    .await
    .map_err(|_| ApiError::internal())?;
    Ok((StatusCode::CREATED, Json(row)))
}

pub async fn update_supplier(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Path(supplier_id): Path<Uuid>,
    Json(input): Json<UpdateSupplierRequest>,
) -> Result<Json<SupplierResponse>, ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await
        .map_err(|_| ApiError::validation("unauthorized: invalid credentials or session"))?;
    if input.expected_version < 1 {
        return Err(ApiError::validation("expected_version must be positive"));
    }
    let name = input.name.trim().to_owned();
    if name.is_empty() {
        return Err(ApiError::validation("supplier name must not be empty"));
    }
    let row = sqlx::query_as::<_, SupplierResponse>(
        "UPDATE suppliers
         SET name = $1, external_reference = $2, notes = $3,
             version = version + 1, updated_at = now()
         WHERE id = $4 AND status = 'active' AND version = $5
         RETURNING id, name, external_reference, notes, status, version",
    )
    .bind(name)
    .bind(normalize_optional(input.external_reference))
    .bind(normalize_optional(input.notes))
    .bind(supplier_id)
    .bind(input.expected_version)
    .fetch_optional(&db)
    .await
    .map_err(|_| ApiError::internal())?;

    match row {
        Some(updated) => Ok(Json(updated)),
        None => {
            let exists = sqlx::query_scalar::<_, bool>(
                "SELECT EXISTS(SELECT 1 FROM suppliers WHERE id = $1 AND status = 'active')",
            )
            .bind(supplier_id)
            .fetch_one(&db)
            .await
            .map_err(|_| ApiError::internal())?;
            if exists {
                Err(ApiError::conflict(
                    "conflict: supplier changed; reload it and retry",
                ))
            } else {
                Err(ApiError::not_found())
            }
        }
    }
}

pub async fn archive_supplier(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Path(supplier_id): Path<Uuid>,
    Json(input): Json<ArchiveSupplierRequest>,
) -> Result<StatusCode, ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await
        .map_err(|_| ApiError::validation("unauthorized: invalid credentials or session"))?;
    if input.expected_version < 1 {
        return Err(ApiError::validation("expected_version must be positive"));
    }
    let result = sqlx::query(
        "UPDATE suppliers SET status = 'archived', version = version + 1, updated_at = now()
         WHERE id = $1 AND status = 'active' AND version = $2",
    )
    .bind(supplier_id)
    .bind(input.expected_version)
    .execute(&db)
    .await
    .map_err(|_| ApiError::internal())?;
    if result.rows_affected() == 0 {
        let exists = sqlx::query_scalar::<_, bool>(
            "SELECT EXISTS(SELECT 1 FROM suppliers WHERE id = $1 AND status = 'active')",
        )
        .bind(supplier_id)
        .fetch_one(&db)
        .await
        .map_err(|_| ApiError::internal())?;
        if exists {
            return Err(ApiError::conflict(
                "conflict: supplier changed; reload it and retry",
            ));
        }
        return Err(ApiError::not_found());
    }
    Ok(StatusCode::NO_CONTENT)
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value.and_then(|text| {
        let trimmed = text.trim().to_owned();
        (!trimmed.is_empty()).then_some(trimmed)
    })
}
