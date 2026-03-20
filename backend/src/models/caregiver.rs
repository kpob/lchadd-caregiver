use serde::{Deserialize, Serialize};

/// DB row — matches caregivers table columns exactly
#[derive(Debug, sqlx::FromRow)]
pub struct Caregiver {
    pub id: String,
    pub email: String,
    pub password_hash: String,
    pub full_name: String,
    pub created_at: String,
}

/// POST /auth/register request body
#[derive(Debug, Deserialize)]
pub struct RegisterRequest {
    pub email: String,
    pub password: String,
    pub full_name: String,
}

/// POST /auth/login request body
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Response returned after successful register or login
#[derive(Debug, Serialize)]
pub struct AuthResponse {
    pub token: String,
    pub caregiver_id: String,
    pub email: String,
    pub full_name: String,
}
