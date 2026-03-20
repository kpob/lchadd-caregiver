use axum::{extract::State, http::StatusCode, Json};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    auth::jwt::AuthenticatedCaregiver,
    error::{AppError, AppResult},
    models::symptom_log::{CreateSymptomLogRequest, SymptomLog},
};

pub async fn create_symptom_log(
    State(pool): State<SqlitePool>,
    AuthenticatedCaregiver(claims): AuthenticatedCaregiver,
    Json(req): Json<CreateSymptomLogRequest>,
) -> AppResult<(StatusCode, Json<SymptomLog>)> {
    if !(1..=10).contains(&req.severity) {
        return Err(AppError::BadRequest("severity must be between 1 and 10".into()));
    }

    if req.symptom.trim().is_empty() {
        return Err(AppError::BadRequest("symptom cannot be empty".into()));
    }

    // Ensure the authenticated caregiver is linked to this patient
    let authorized = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM caregiver_patients WHERE caregiver_id = ? AND patient_id = ?",
    )
    .bind(&claims.sub)
    .bind(&req.patient_id)
    .fetch_one(&pool)
    .await?;

    if authorized == 0 {
        return Err(AppError::NotFound);
    }

    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO symptom_logs (id, patient_id, caregiver_id, symptom, severity, notes)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.patient_id)
    .bind(&claims.sub)
    .bind(&req.symptom)
    .bind(req.severity)
    .bind(&req.notes)
    .execute(&pool)
    .await?;

    let log = sqlx::query_as::<_, SymptomLog>("SELECT * FROM symptom_logs WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await?;

    Ok((StatusCode::CREATED, Json(log)))
}

pub async fn list_symptom_logs(
    State(pool): State<SqlitePool>,
    AuthenticatedCaregiver(claims): AuthenticatedCaregiver,
) -> AppResult<Json<Vec<SymptomLog>>> {
    // Returns all logs the authenticated caregiver authored, across all their patients
    let logs = sqlx::query_as::<_, SymptomLog>(
        "SELECT * FROM symptom_logs WHERE caregiver_id = ? ORDER BY logged_at DESC",
    )
    .bind(&claims.sub)
    .fetch_all(&pool)
    .await?;

    Ok(Json(logs))
}

pub async fn list_symptom_logs_for_patient(
    State(pool): State<SqlitePool>,
    AuthenticatedCaregiver(claims): AuthenticatedCaregiver,
    axum::extract::Path(patient_id): axum::extract::Path<String>,
) -> AppResult<Json<Vec<SymptomLog>>> {
    // Verify caregiver is linked to this patient
    let authorized = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM caregiver_patients WHERE caregiver_id = ? AND patient_id = ?",
    )
    .bind(&claims.sub)
    .bind(&patient_id)
    .fetch_one(&pool)
    .await?;

    if authorized == 0 {
        return Err(AppError::NotFound);
    }

    let logs = sqlx::query_as::<_, SymptomLog>(
        "SELECT * FROM symptom_logs WHERE patient_id = ? ORDER BY logged_at DESC",
    )
    .bind(&patient_id)
    .fetch_all(&pool)
    .await?;

    Ok(Json(logs))
}
