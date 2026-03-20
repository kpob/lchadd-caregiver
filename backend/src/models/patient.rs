use serde::{Deserialize, Serialize};

/// DB row — matches patients table columns exactly
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct Patient {
    pub id: String,
    pub full_name: String,
    pub date_of_birth: Option<String>,
    pub created_at: String,
}

/// POST /patients request body
#[derive(Debug, Deserialize)]
pub struct CreatePatientRequest {
    pub full_name: String,
    pub date_of_birth: Option<String>,
}

/// POST /patients/:id/caregivers — link an existing caregiver to a patient
#[derive(Debug, Deserialize)]
pub struct LinkCaregiverRequest {
    pub caregiver_id: String,
}
