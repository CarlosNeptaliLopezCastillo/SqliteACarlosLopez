use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use chrono::NaiveDateTime;

#[derive(Serialize, Deserialize, FromRow, Clone)]
pub struct User {
    pub id: i32,
    pub uuid: String,
    pub identification_number: String,
    pub username: String,
    pub role: String,
    pub password_hash: String,
    pub security_questions_encrypted: String,
    pub created_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize, FromRow, Clone)]
pub struct Patient {
    pub id: i32,
    pub patient_uuid: String,
    pub identification_number: String,
    pub first_name: String,
    pub last_name: String,
    pub birth_date: Option<NaiveDateTime>,
    pub gender: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub nationality: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_phone: Option<String>,
    pub emergency_contact_relationship: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize, FromRow, Clone)]
pub struct UciRecord {
    pub id: i32,
    pub patient_id: i32,
    pub patient_uuid: String,
    pub admission_date: NaiveDateTime,
    pub discharge_date: Option<NaiveDateTime>,
    pub attending_physician: String,
    pub diagnosis: String,
    pub treatment: String,
    pub vital_signs: Option<String>,
    pub nurse_notes: Option<String>,
    pub created_by: String,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Serialize, Deserialize, FromRow, Clone)]
pub struct VariableCatalog {
    pub id: i32,
    pub variable_name: String,
    pub variable_type: String,
    pub required: bool,
    pub validation_rules: Option<String>,
    pub description: Option<String>,
}

#[derive(Serialize, Deserialize, FromRow, Clone)]
pub struct ValidationMatrix {
    pub id: i32,
    pub variable_id: i32,
    pub validation_rule: String,
    pub error_message: String,
}

#[derive(Serialize, Deserialize)]
pub struct LoginForm {
    pub identification_number: String,
    pub password: String,
}

#[derive(Serialize, Deserialize)]
pub struct RegistrationForm {
    pub identification_number: String,
    pub username: String,
    pub role: String,
    pub password: String,
    pub security_questions: Vec<SecurityQuestion>,
}

#[derive(Serialize, Deserialize)]
pub struct SecurityQuestion {
    pub question: String,
    pub answer: String,
}

#[derive(Serialize, Deserialize)]
pub struct PasswordRecoveryRequest {
    pub identification_number: String,
    pub answers: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct NewPatientForm {
    pub identification_number: String,
    pub first_name: String,
    pub last_name: String,
    pub birth_date: Option<String>,
    pub gender: String,
    pub phone: Option<String>,
    pub address: Option<String>,
    pub city: Option<String>,
    pub province: Option<String>,
    pub nationality: Option<String>,
    pub emergency_contact_name: Option<String>,
    pub emergency_contact_phone: Option<String>,
    pub emergency_contact_relationship: Option<String>,
    // UCI-specific fields
    pub admission_date: String,
    pub attending_physician: String,
    pub diagnosis: String,
    pub treatment: String,
    pub vital_signs: Option<String>,
    pub nurse_notes: Option<String>,
}

#[derive(Serialize, Deserialize)]
pub struct ExportRequest {
    pub year: i32,
    pub month: u32,
    pub professional_id: String,
}