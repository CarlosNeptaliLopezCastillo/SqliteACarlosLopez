use sqlx::{SqlitePool, Row};
use anyhow::Result;
use crate::models::*;
use chrono::Utc;
use uuid::Uuid;

pub struct Database {
    pool: SqlitePool,
}

impl Database {
    pub async fn new(database_url: &str) -> Result<Self> {
        let pool = SqlitePool::connect(database_url).await?;
        
        // Run migrations
        Self::run_migrations(&pool).await?;
        
        Ok(Database { pool })
    }
    
    async fn run_migrations(pool: &SqlitePool) -> Result<()> {
        // Create tables
        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS users (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                uuid TEXT UNIQUE NOT NULL,
                identification_number TEXT UNIQUE NOT NULL,
                username TEXT NOT NULL,
                role TEXT NOT NULL,
                password_hash TEXT NOT NULL,
                security_questions_encrypted TEXT NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        ).execute(pool).await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS patients (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                patient_uuid TEXT UNIQUE NOT NULL,
                identification_number TEXT UNIQUE NOT NULL,
                first_name TEXT NOT NULL,
                last_name TEXT NOT NULL,
                birth_date DATETIME,
                gender TEXT NOT NULL,
                phone TEXT,
                address TEXT,
                city TEXT,
                province TEXT,
                nationality TEXT,
                emergency_contact_name TEXT,
                emergency_contact_phone TEXT,
                emergency_contact_relationship TEXT,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP
            )
            "#,
        ).execute(pool).await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS uci_records (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                patient_id INTEGER NOT NULL,
                patient_uuid TEXT NOT NULL,
                admission_date DATETIME NOT NULL,
                discharge_date DATETIME,
                attending_physician TEXT NOT NULL,
                diagnosis TEXT NOT NULL,
                treatment TEXT NOT NULL,
                vital_signs TEXT,
                nurse_notes TEXT,
                created_by TEXT NOT NULL,
                created_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                updated_at DATETIME DEFAULT CURRENT_TIMESTAMP,
                FOREIGN KEY (patient_id) REFERENCES patients(id)
            )
            "#,
        ).execute(pool).await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS variable_catalog (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                variable_name TEXT NOT NULL,
                variable_type TEXT NOT NULL,
                required BOOLEAN NOT NULL DEFAULT 0,
                validation_rules TEXT,
                description TEXT
            )
            "#,
        ).execute(pool).await?;

        sqlx::query(
            r#"
            CREATE TABLE IF NOT EXISTS validation_matrix (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                variable_id INTEGER NOT NULL,
                validation_rule TEXT NOT NULL,
                error_message TEXT NOT NULL,
                FOREIGN KEY (variable_id) REFERENCES variable_catalog(id)
            )
            "#,
        ).execute(pool).await?;

        Ok(())
    }
    
    pub async fn get_user_by_identification(&self, identification_number: &str) -> Result<Option<User>> {
        let user = sqlx::query_as::<_, User>(
            "SELECT * FROM users WHERE identification_number = ?"
        )
        .bind(identification_number)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(user)
    }
    
    pub async fn create_user(&self, form: &RegistrationForm) -> Result<i32> {
        let uuid = Uuid::new_v4().to_string();
        
        let result = sqlx::query(
            "INSERT INTO users (uuid, identification_number, username, role, password_hash, security_questions_encrypted) VALUES (?, ?, ?, ?, ?, ?)"
        )
        .bind(&uuid)
        .bind(&form.identification_number)
        .bind(&form.username)
        .bind(&form.role)
        .bind("") // We'll set the hash later in the handler
        .bind("") // We'll set the encrypted questions later in the handler
        .execute(&self.pool)
        .await?;
        
        Ok(result.last_insert_rowid() as i32)
    }
    
    pub async fn update_user_password(&self, identification_number: &str, password_hash: &str, encrypted_questions: &str) -> Result<()> {
        sqlx::query(
            "UPDATE users SET password_hash = ?, security_questions_encrypted = ? WHERE identification_number = ?"
        )
        .bind(password_hash)
        .bind(encrypted_questions)
        .bind(identification_number)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn get_patient_by_identification(&self, identification_number: &str) -> Result<Option<Patient>> {
        let patient = sqlx::query_as::<_, Patient>(
            "SELECT * FROM patients WHERE identification_number = ?"
        )
        .bind(identification_number)
        .fetch_optional(&self.pool)
        .await?;
        
        Ok(patient)
    }
    
    pub async fn create_patient(&self, patient: &NewPatientForm) -> Result<i32> {
        let patient_uuid = Uuid::new_v4().to_string();
        
        let birth_date = if let Some(date_str) = &patient.birth_date {
            chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d").ok()
                .map(|date| date.and_hms_opt(0, 0, 0).unwrap())
        } else {
            None
        };
        
        let result = sqlx::query(
            "INSERT INTO patients (patient_uuid, identification_number, first_name, last_name, birth_date, gender, phone, address, city, province, nationality, emergency_contact_name, emergency_contact_phone, emergency_contact_relationship) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(&patient_uuid)
        .bind(&patient.identification_number)
        .bind(&patient.first_name.to_uppercase())
        .bind(&patient.last_name.to_uppercase())
        .bind(birth_date)
        .bind(&patient.gender)
        .bind(&patient.phone.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.address.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.city.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.province.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.nationality.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.emergency_contact_name.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.emergency_contact_phone.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.emergency_contact_relationship.as_ref().map(|s| s.to_uppercase()))
        .execute(&self.pool)
        .await?;
        
        Ok(result.last_insert_rowid() as i32)
    }
    
    pub async fn update_patient(&self, patient_id: i32, patient: &NewPatientForm) -> Result<()> {
        let birth_date = if let Some(date_str) = &patient.birth_date {
            chrono::NaiveDate::parse_from_str(date_str, "%Y-%m-%d").ok()
                .map(|date| date.and_hms_opt(0, 0, 0).unwrap())
        } else {
            None
        };
        
        sqlx::query(
            "UPDATE patients SET first_name = ?, last_name = ?, birth_date = ?, gender = ?, phone = ?, address = ?, city = ?, province = ?, nationality = ?, emergency_contact_name = ?, emergency_contact_phone = ?, emergency_contact_relationship = ?, updated_at = CURRENT_TIMESTAMP WHERE id = ?"
        )
        .bind(&patient.first_name.to_uppercase())
        .bind(&patient.last_name.to_uppercase())
        .bind(birth_date)
        .bind(&patient.gender)
        .bind(&patient.phone.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.address.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.city.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.province.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.nationality.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.emergency_contact_name.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.emergency_contact_phone.as_ref().map(|s| s.to_uppercase()))
        .bind(&patient.emergency_contact_relationship.as_ref().map(|s| s.to_uppercase()))
        .bind(patient_id)
        .execute(&self.pool)
        .await?;
        
        Ok(())
    }
    
    pub async fn create_uci_record(&self, patient_id: i32, patient_uuid: String, form: &NewPatientForm, created_by: &str) -> Result<i32> {
        let admission_date = chrono::NaiveDateTime::parse_from_str(&form.admission_date, "%Y-%m-%dT%H:%M").unwrap();
        
        let result = sqlx::query(
            "INSERT INTO uci_records (patient_id, patient_uuid, admission_date, attending_physician, diagnosis, treatment, vital_signs, nurse_notes, created_by) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)"
        )
        .bind(patient_id)
        .bind(patient_uuid)
        .bind(admission_date)
        .bind(&form.attending_physician.to_uppercase())
        .bind(&form.diagnosis.to_uppercase())
        .bind(&form.treatment.to_uppercase())
        .bind(form.vital_signs.as_ref().map(|s| s.to_uppercase()))
        .bind(form.nurse_notes.as_ref().map(|s| s.to_uppercase()))
        .bind(created_by)
        .execute(&self.pool)
        .await?;
        
        Ok(result.last_insert_rowid() as i32)
    }
    
    pub async fn get_all_uci_records(&self) -> Result<Vec<(UciRecord, Patient)>> {
        let records = sqlx::query(
            "SELECT ur.*, p.* FROM uci_records ur JOIN patients p ON ur.patient_id = p.id ORDER BY ur.created_at DESC"
        )
        .fetch_all(&self.pool)
        .await?;
        
        let mut result = Vec::new();
        for row in records {
            let uci_record: UciRecord = sqlx::from_row(row)?;
            // Since we joined with patients table, we need to extract patient data separately
            let patient = Patient {
                id: row.try_get("id")?,
                patient_uuid: row.try_get("patient_uuid")?,
                identification_number: row.try_get("identification_number")?,
                first_name: row.try_get("first_name")?,
                last_name: row.try_get("last_name")?,
                birth_date: row.try_get("birth_date")?,
                gender: row.try_get("gender")?,
                phone: row.try_get("phone")?,
                address: row.try_get("address")?,
                city: row.try_get("city")?,
                province: row.try_get("province")?,
                nationality: row.try_get("nationality")?,
                emergency_contact_name: row.try_get("emergency_contact_name")?,
                emergency_contact_phone: row.try_get("emergency_contact_phone")?,
                emergency_contact_relationship: row.try_get("emergency_contact_relationship")?,
                created_at: row.try_get("created_at")?,
                updated_at: row.try_get("updated_at")?,
            };
            result.push((uci_record, patient));
        }
        
        Ok(result)
    }
    
    pub async fn get_uci_records_by_month_year(&self, year: i32, month: u32) -> Result<Vec<(UciRecord, Patient)>> {
        let records = sqlx::query(
            "SELECT ur.*, p.* FROM uci_records ur JOIN patients p ON ur.patient_id = p.id WHERE strftime('%Y', ur.created_at) = ? AND strftime('%m', ur.created_at) = ? ORDER BY ur.created_at DESC"
        )
        .bind(year.to_string())
        .bind(format!("{:02}", month))
        .fetch_all(&self.pool)
        .await?;
        
        let mut result = Vec::new();
        for row in records {
            let uci_record: UciRecord = sqlx::from_row(row)?;
            let patient = Patient {
                id: row.try_get("id")?,
                patient_uuid: row.try_get("patient_uuid")?,
                identification_number: row.try_get("identification_number")?,
                first_name: row.try_get("first_name")?,
                last_name: row.try_get("last_name")?,
                birth_date: row.try_get("birth_date")?,
                gender: row.try_get("gender")?,
                phone: row.try_get("phone")?,
                address: row.try_get("address")?,
                city: row.try_get("city")?,
                province: row.try_get("province")?,
                nationality: row.try_get("nationality")?,
                emergency_contact_name: row.try_get("emergency_contact_name")?,
                emergency_contact_phone: row.try_get("emergency_contact_phone")?,
                emergency_contact_relationship: row.try_get("emergency_contact_relationship")?,
                created_at: row.try_get("created_at")?,
                updated_at: row.try_get("updated_at")?,
            };
            result.push((uci_record, patient));
        }
        
        Ok(result)
    }
    
    pub async fn get_variable_catalog(&self) -> Result<Vec<VariableCatalog>> {
        let variables = sqlx::query_as::<_, VariableCatalog>(
            "SELECT * FROM variable_catalog"
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(variables)
    }
    
    pub async fn get_validation_matrix(&self) -> Result<Vec<ValidationMatrix>> {
        let validations = sqlx::query_as::<_, ValidationMatrix>(
            "SELECT * FROM validation_matrix"
        )
        .fetch_all(&self.pool)
        .await?;
        
        Ok(validations)
    }
}