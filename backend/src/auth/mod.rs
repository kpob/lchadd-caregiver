pub mod jwt;

use axum::{extract::State, http::StatusCode, Json};
use bcrypt::{hash, verify, DEFAULT_COST};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    auth::jwt::create_token,
    error::{AppError, AppResult},
    models::caregiver::{AuthResponse, Caregiver, LoginRequest, RegisterRequest},
};

pub async fn register(
    State(pool): State<SqlitePool>,
    Json(req): Json<RegisterRequest>,
) -> AppResult<(StatusCode, Json<AuthResponse>)> {
    if req.email.is_empty() || req.password.is_empty() || req.full_name.is_empty() {
        return Err(AppError::BadRequest("email, password, and full_name are required".into()));
    }

    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM caregivers WHERE email = ?",
    )
    .bind(&req.email)
    .fetch_one(&pool)
    .await?;

    if existing > 0 {
        return Err(AppError::BadRequest("email already registered".into()));
    }

    let id = Uuid::new_v4().to_string();
    let password_hash = hash(&req.password, DEFAULT_COST).map_err(|_| AppError::Internal)?;

    sqlx::query(
        "INSERT INTO caregivers (id, email, password_hash, full_name) VALUES (?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.email)
    .bind(&password_hash)
    .bind(&req.full_name)
    .execute(&pool)
    .await?;

    let token = create_token(&id, &req.email).map_err(|_| AppError::Internal)?;

    Ok((
        StatusCode::CREATED,
        Json(AuthResponse {
            token,
            caregiver_id: id,
            email: req.email,
            full_name: req.full_name,
        }),
    ))
}

pub async fn login(
    State(pool): State<SqlitePool>,
    Json(req): Json<LoginRequest>,
) -> AppResult<Json<AuthResponse>> {
    let caregiver = sqlx::query_as::<_, Caregiver>(
        "SELECT * FROM caregivers WHERE email = ?",
    )
    .bind(&req.email)
    .fetch_optional(&pool)
    .await?
    .ok_or(AppError::Unauthorized)?;

    let valid = verify(&req.password, &caregiver.password_hash).map_err(|_| AppError::Internal)?;

    if !valid {
        return Err(AppError::Unauthorized);
    }

    let token = create_token(&caregiver.id, &caregiver.email).map_err(|_| AppError::Internal)?;

    Ok(Json(AuthResponse {
        token,
        caregiver_id: caregiver.id,
        email: caregiver.email,
        full_name: caregiver.full_name,
    }))
}
