use serde::{Deserialize, Serialize};

/// DB row — matches symptom_logs table columns exactly
#[derive(Debug, Serialize, sqlx::FromRow)]
pub struct SymptomLog {
    pub id: String,
    pub patient_id: String,
    pub caregiver_id: String,
    pub symptom: String,
    pub severity: i64,
    pub notes: Option<String>,
    pub logged_at: String,
}

/// POST /symptoms request body
#[derive(Debug, Deserialize)]
pub struct CreateSymptomLogRequest {
    pub patient_id: String,
    pub symptom: String,
    pub severity: i64,
    pub notes: Option<String>,
}
