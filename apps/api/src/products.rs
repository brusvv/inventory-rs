use axum::{
    Json,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use inventory_domain::{Product, ProductVariant};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::{FromRow, PgPool};
use uuid::Uuid;

#[derive(Debug, Serialize)]
pub(crate) struct ApiError {
    error: String,
}

impl ApiError {
    pub(crate) fn bad_request(message: impl Into<String>) -> Self {
        Self {
            error: message.into(),
        }
    }
    pub(crate) fn not_found(message: impl Into<String>) -> Self {
        Self {
            error: message.into(),
        }
    }
    pub(crate) fn conflict(message: impl Into<String>) -> Self {
        Self {
            error: message.into(),
        }
    }
    pub(crate) fn internal() -> Self {
        Self {
            error: "internal server error".to_owned(),
        }
    }
    pub(crate) fn unauthorized() -> Self {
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
pub struct Pagination {
    limit: Option<i64>,
    offset: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct CreateProductRequest {
    pub sku: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateProductRequest {
    pub expected_version: i64,
    pub sku: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateVariantRequest {
    pub variant_code: String,
    pub name: String,
    pub diameter_mm: Option<Decimal>,
    pub thickness_mm: Option<Decimal>,
    pub shape: Option<String>,
    pub material: Option<String>,
    pub foam_present: Option<bool>,
    pub pieces_per_pack: Option<Decimal>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateVariantRequest {
    pub expected_version: i64,
    pub variant_code: String,
    pub name: String,
    pub diameter_mm: Option<Decimal>,
    pub thickness_mm: Option<Decimal>,
    pub shape: Option<String>,
    pub material: Option<String>,
    pub foam_present: Option<bool>,
    pub pieces_per_pack: Option<Decimal>,
}

#[derive(Debug, Deserialize)]
pub struct ArchiveRequest {
    pub expected_version: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct ProductResponse {
    pub id: Uuid,
    pub sku: Option<String>,
    pub name: String,
    pub brand: Option<String>,
    pub description: Option<String>,
    pub status: String,
    pub version: i64,
}

#[derive(Debug, Serialize, FromRow)]
pub struct VariantResponse {
    pub id: Uuid,
    pub product_id: Uuid,
    pub variant_code: String,
    pub name: String,
    pub diameter_mm: Option<Decimal>,
    pub thickness_mm: Option<Decimal>,
    pub shape: Option<String>,
    pub material: Option<String>,
    pub foam_present: Option<bool>,
    pub pieces_per_pack: Option<Decimal>,
    pub status: String,
    pub version: i64,
}

pub async fn list_products(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Query(pagination): Query<Pagination>,
) -> Result<Json<Vec<ProductResponse>>, ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await?;
    let limit = pagination.limit.unwrap_or(50).clamp(1, 100);
    let offset = pagination.offset.unwrap_or(0).max(0);
    let products = sqlx::query_as::<_, ProductResponse>(
        "SELECT id, sku, name, brand, description, status, version
         FROM products WHERE status = 'active'
         ORDER BY name, id LIMIT $1 OFFSET $2",
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(&db)
    .await
    .map_err(|_| ApiError::internal())?;
    Ok(Json(products))
}

pub async fn create_product(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Json(input): Json<CreateProductRequest>,
) -> Result<(StatusCode, Json<ProductResponse>), ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await?;
    let product = Product {
        id: Uuid::new_v4(),
        sku: normalize_optional(input.sku),
        name: input.name.trim().to_owned(),
        brand: normalize_optional(input.brand),
        description: normalize_optional(input.description),
    };
    product
        .validate()
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    let result = sqlx::query_as::<_, ProductResponse>(
        "INSERT INTO products (id, sku, name, brand, description)
         VALUES ($1, $2, $3, $4, $5)
         RETURNING id, sku, name, brand, description, status, version",
    )
    .bind(product.id)
    .bind(product.sku)
    .bind(product.name)
    .bind(product.brand)
    .bind(product.description)
    .fetch_one(&db)
    .await;

    match result {
        Ok(created) => Ok((StatusCode::CREATED, Json(created))),
        Err(error) if is_unique_violation(&error) => {
            Err(ApiError::conflict("conflict: SKU already exists"))
        }
        Err(_) => Err(ApiError::internal()),
    }
}

pub async fn update_product(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Path(product_id): Path<Uuid>,
    Json(input): Json<UpdateProductRequest>,
) -> Result<Json<ProductResponse>, ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await?;
    if input.expected_version < 1 {
        return Err(ApiError::bad_request("expected_version must be positive"));
    }
    let product = Product {
        id: product_id,
        sku: normalize_optional(input.sku),
        name: input.name.trim().to_owned(),
        brand: normalize_optional(input.brand),
        description: normalize_optional(input.description),
    };
    product
        .validate()
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    let result = sqlx::query_as::<_, ProductResponse>(
        "UPDATE products
         SET sku = $1, name = $2, brand = $3, description = $4,
             version = version + 1, updated_at = now()
         WHERE id = $5 AND status = 'active' AND version = $6
         RETURNING id, sku, name, brand, description, status, version",
    )
    .bind(product.sku)
    .bind(product.name)
    .bind(product.brand)
    .bind(product.description)
    .bind(product_id)
    .bind(input.expected_version)
    .fetch_optional(&db)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            ApiError::conflict("conflict: SKU already exists")
        } else {
            ApiError::internal()
        }
    })?;

    match result {
        Some(updated) => Ok(Json(updated)),
        None => Err(product_version_conflict(&db, product_id).await?),
    }
}

pub async fn archive_product(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Path(product_id): Path<Uuid>,
    Json(input): Json<ArchiveRequest>,
) -> Result<StatusCode, ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await?;
    if input.expected_version < 1 {
        return Err(ApiError::bad_request("expected_version must be positive"));
    }

    let mut tx = db.begin().await.map_err(|_| ApiError::internal())?;
    let archived = sqlx::query(
        "UPDATE products SET status = 'archived', version = version + 1, updated_at = now()
         WHERE id = $1 AND status = 'active' AND version = $2",
    )
    .bind(product_id)
    .bind(input.expected_version)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::internal())?;

    if archived.rows_affected() == 0 {
        tx.rollback().await.map_err(|_| ApiError::internal())?;
        return Err(product_version_conflict(&db, product_id).await?);
    }

    sqlx::query(
        "UPDATE product_variants SET status = 'archived', version = version + 1
         WHERE product_id = $1 AND status = 'active'",
    )
    .bind(product_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::internal())?;

    tx.commit().await.map_err(|_| ApiError::internal())?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn list_variants(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Path(product_id): Path<Uuid>,
) -> Result<Json<Vec<VariantResponse>>, ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await?;
    let variants = sqlx::query_as::<_, VariantResponse>(
        "SELECT id, product_id, variant_code, name, diameter_mm, thickness_mm,
                shape, material, foam_present, pieces_per_pack, status, version
         FROM product_variants
         WHERE product_id = $1 AND status = 'active'
         ORDER BY name, variant_code",
    )
    .bind(product_id)
    .fetch_all(&db)
    .await
    .map_err(|_| ApiError::internal())?;
    Ok(Json(variants))
}

pub async fn create_variant(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Path(product_id): Path<Uuid>,
    Json(input): Json<CreateVariantRequest>,
) -> Result<(StatusCode, Json<VariantResponse>), ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await?;
    let variant = ProductVariant {
        id: Uuid::new_v4(),
        product_id,
        variant_code: input.variant_code.trim().to_owned(),
        name: input.name.trim().to_owned(),
        diameter_mm: input.diameter_mm,
        thickness_mm: input.thickness_mm,
        shape: normalize_optional(input.shape),
        material: normalize_optional(input.material),
        foam_present: input.foam_present,
        pieces_per_pack: input.pieces_per_pack,
    };
    variant
        .validate()
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM products WHERE id = $1 AND status = 'active')",
    )
    .bind(product_id)
    .fetch_one(&db)
    .await
    .map_err(|_| ApiError::internal())?;
    if !exists {
        return Err(ApiError::not_found(
            "not found: active product does not exist",
        ));
    }

    let result = sqlx::query_as::<_, VariantResponse>(
        "INSERT INTO product_variants (
            id, product_id, variant_code, name, diameter_mm, thickness_mm,
            shape, material, foam_present, pieces_per_pack
         ) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10)
         RETURNING id, product_id, variant_code, name, diameter_mm, thickness_mm,
                   shape, material, foam_present, pieces_per_pack, status, version",
    )
    .bind(variant.id)
    .bind(variant.product_id)
    .bind(variant.variant_code)
    .bind(variant.name)
    .bind(variant.diameter_mm)
    .bind(variant.thickness_mm)
    .bind(variant.shape)
    .bind(variant.material)
    .bind(variant.foam_present)
    .bind(variant.pieces_per_pack)
    .fetch_one(&db)
    .await;

    match result {
        Ok(created) => Ok((StatusCode::CREATED, Json(created))),
        Err(error) if is_unique_violation(&error) => Err(ApiError::conflict(
            "conflict: variant code already exists for product",
        )),
        Err(_) => Err(ApiError::internal()),
    }
}

pub async fn update_variant(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Path((product_id, variant_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<UpdateVariantRequest>,
) -> Result<Json<VariantResponse>, ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await?;
    if input.expected_version < 1 {
        return Err(ApiError::bad_request("expected_version must be positive"));
    }
    let variant = ProductVariant {
        id: variant_id,
        product_id,
        variant_code: input.variant_code.trim().to_owned(),
        name: input.name.trim().to_owned(),
        diameter_mm: input.diameter_mm,
        thickness_mm: input.thickness_mm,
        shape: normalize_optional(input.shape),
        material: normalize_optional(input.material),
        foam_present: input.foam_present,
        pieces_per_pack: input.pieces_per_pack,
    };
    variant
        .validate()
        .map_err(|error| ApiError::bad_request(error.to_string()))?;

    let result = sqlx::query_as::<_, VariantResponse>(
        "UPDATE product_variants
         SET variant_code = $1, name = $2, diameter_mm = $3, thickness_mm = $4,
             shape = $5, material = $6, foam_present = $7, pieces_per_pack = $8,
             version = version + 1
         WHERE id = $9 AND product_id = $10 AND status = 'active' AND version = $11
         RETURNING id, product_id, variant_code, name, diameter_mm, thickness_mm,
                   shape, material, foam_present, pieces_per_pack, status, version",
    )
    .bind(variant.variant_code)
    .bind(variant.name)
    .bind(variant.diameter_mm)
    .bind(variant.thickness_mm)
    .bind(variant.shape)
    .bind(variant.material)
    .bind(variant.foam_present)
    .bind(variant.pieces_per_pack)
    .bind(variant_id)
    .bind(product_id)
    .bind(input.expected_version)
    .fetch_optional(&db)
    .await
    .map_err(|error| {
        if is_unique_violation(&error) {
            ApiError::conflict("conflict: variant code already exists for product")
        } else {
            ApiError::internal()
        }
    })?;

    match result {
        Some(updated) => Ok(Json(updated)),
        None => Err(variant_version_conflict(&db, product_id, variant_id).await?),
    }
}

pub async fn archive_variant(
    State(db): State<PgPool>,
    headers: HeaderMap,
    Path((product_id, variant_id)): Path<(Uuid, Uuid)>,
    Json(input): Json<ArchiveRequest>,
) -> Result<StatusCode, ApiError> {
    let _actor_id = crate::auth::require_user(&db, &headers).await?;
    if input.expected_version < 1 {
        return Err(ApiError::bad_request("expected_version must be positive"));
    }
    let result = sqlx::query(
        "UPDATE product_variants SET status = 'archived', version = version + 1
         WHERE id = $1 AND product_id = $2 AND status = 'active' AND version = $3",
    )
    .bind(variant_id)
    .bind(product_id)
    .bind(input.expected_version)
    .execute(&db)
    .await
    .map_err(|_| ApiError::internal())?;

    if result.rows_affected() == 0 {
        return Err(variant_version_conflict(&db, product_id, variant_id).await?);
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn product_version_conflict(db: &PgPool, product_id: Uuid) -> Result<ApiError, ApiError> {
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM products WHERE id = $1 AND status = 'active')",
    )
    .bind(product_id)
    .fetch_one(db)
    .await
    .map_err(|_| ApiError::internal())?;
    if exists {
        Ok(ApiError::conflict(
            "conflict: product changed; reload it and retry",
        ))
    } else {
        Ok(ApiError::not_found(
            "not found: active product does not exist",
        ))
    }
}

async fn variant_version_conflict(
    db: &PgPool,
    product_id: Uuid,
    variant_id: Uuid,
) -> Result<ApiError, ApiError> {
    let exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(
            SELECT 1 FROM product_variants
            WHERE id = $1 AND product_id = $2 AND status = 'active'
         )",
    )
    .bind(variant_id)
    .bind(product_id)
    .fetch_one(db)
    .await
    .map_err(|_| ApiError::internal())?;
    if exists {
        Ok(ApiError::conflict(
            "conflict: variant changed; reload it and retry",
        ))
    } else {
        Ok(ApiError::not_found(
            "not found: active variant does not exist",
        ))
    }
}

fn normalize_optional(value: Option<String>) -> Option<String> {
    value.and_then(|text| {
        let trimmed = text.trim().to_owned();
        (!trimmed.is_empty()).then_some(trimmed)
    })
}

fn is_unique_violation(error: &sqlx::Error) -> bool {
    error
        .as_database_error()
        .and_then(|database_error| database_error.code())
        .is_some_and(|code| code == "23505")
}
