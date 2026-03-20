use axum::{extract::State, http::StatusCode, Json};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::{
    auth::jwt::AuthenticatedCaregiver,
    error::{AppError, AppResult},
    models::patient::{CreatePatientRequest, LinkCaregiverRequest, Patient},
};

/// Create a patient and automatically link the creating caregiver to them
pub async fn create_patient(
    State(pool): State<SqlitePool>,
    AuthenticatedCaregiver(claims): AuthenticatedCaregiver,
    Json(req): Json<CreatePatientRequest>,
) -> AppResult<(StatusCode, Json<Patient>)> {
    if req.full_name.trim().is_empty() {
        return Err(AppError::BadRequest("full_name is required".into()));
    }

    let id = Uuid::new_v4().to_string();

    sqlx::query(
        "INSERT INTO patients (id, full_name, date_of_birth) VALUES (?, ?, ?)",
    )
    .bind(&id)
    .bind(&req.full_name)
    .bind(&req.date_of_birth)
    .execute(&pool)
    .await?;

    // Automatically link the creating caregiver to the new patient
    sqlx::query(
        "INSERT INTO caregiver_patients (caregiver_id, patient_id) VALUES (?, ?)",
    )
    .bind(&claims.sub)
    .bind(&id)
    .execute(&pool)
    .await?;

    let patient = sqlx::query_as::<_, Patient>("SELECT * FROM patients WHERE id = ?")
        .bind(&id)
        .fetch_one(&pool)
        .await?;

    Ok((StatusCode::CREATED, Json(patient)))
}

/// List all patients linked to the authenticated caregiver
pub async fn list_patients(
    State(pool): State<SqlitePool>,
    AuthenticatedCaregiver(claims): AuthenticatedCaregiver,
) -> AppResult<Json<Vec<Patient>>> {
    let patients = sqlx::query_as::<_, Patient>(
        "SELECT p.* FROM patients p
         JOIN caregiver_patients cp ON cp.patient_id = p.id
         WHERE cp.caregiver_id = ?
         ORDER BY p.created_at DESC",
    )
    .bind(&claims.sub)
    .fetch_all(&pool)
    .await?;

    Ok(Json(patients))
}

/// Link an additional caregiver to a patient (only by a caregiver already linked to that patient)
pub async fn link_caregiver_to_patient(
    State(pool): State<SqlitePool>,
    AuthenticatedCaregiver(claims): AuthenticatedCaregiver,
    axum::extract::Path(patient_id): axum::extract::Path<String>,
    Json(req): Json<LinkCaregiverRequest>,
) -> AppResult<StatusCode> {
    // Only a caregiver already linked to the patient can link others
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

    // Verify the target caregiver exists
    let target_exists = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM caregivers WHERE id = ?",
    )
    .bind(&req.caregiver_id)
    .fetch_one(&pool)
    .await?;

    if target_exists == 0 {
        return Err(AppError::BadRequest("caregiver not found".into()));
    }

    sqlx::query(
        "INSERT OR IGNORE INTO caregiver_patients (caregiver_id, patient_id) VALUES (?, ?)",
    )
    .bind(&req.caregiver_id)
    .bind(&patient_id)
    .execute(&pool)
    .await?;

    Ok(StatusCode::NO_CONTENT)
}
