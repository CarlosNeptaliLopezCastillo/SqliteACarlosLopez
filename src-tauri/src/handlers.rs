use tauri::State;
use serde_json::Value;
use anyhow::Result;

use crate::{
    models::*,
    utils::{hash_password, verify_password, validate_ecuadorian_id, validate_role, validate_gender, format_for_quality_standards},
    database::Database,
};

use std::sync::Mutex;

pub struct AppState {
    pub db: Mutex<Database>,
    pub current_user: Mutex<Option<User>>,
}

#[tauri::command]
pub async fn login_user(state: State<'_, AppState>, form: LoginForm) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    
    // Validate identification number format if it's an Ecuadorian ID
    if form.identification_number.len() == 10 && form.identification_number.chars().all(|c| c.is_ascii_digit()) {
        if !validate_ecuadorian_id(&form.identification_number).map_err(|e| e.to_string())? {
            return Err("Número de identificación inválido".to_string());
        }
    }
    
    let user = db.get_user_by_identification(&form.identification_number)
        .await
        .map_err(|e| e.to_string())?;
    
    match user {
        Some(u) => {
            if verify_password(&form.password, &u.password_hash).map_err(|e| e.to_string())? {
                // Update current user in state
                *state.current_user.lock().unwrap() = Some(u.clone());
                
                Ok(serde_json::json!({
                    "success": true,
                    "message": "Inicio de sesión exitoso",
                    "user": {
                        "id": u.id,
                        "username": u.username,
                        "role": u.role,
                        "identification_number": u.identification_number
                    }
                }))
            } else {
                Err("Contraseña incorrecta".to_string())
            }
        },
        None => Err("Usuario no encontrado".to_string()),
    }
}

#[tauri::command]
pub async fn register_user(state: State<'_, AppState>, form: RegistrationForm) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    
    // Validate identification number format if it's an Ecuadorian ID
    if form.identification_number.len() == 10 && form.identification_number.chars().all(|c| c.is_ascii_digit()) {
        if !validate_ecuadorian_id(&form.identification_number).map_err(|e| e.to_string())? {
            return Err("Número de identificación inválido".to_string());
        }
    }
    
    // Validate role
    if !validate_role(&form.role) {
        return Err("Rol no válido".to_string());
    }
    
    // Check if user already exists
    if db.get_user_by_identification(&form.identification_number)
        .await
        .map_err(|e| e.to_string())?
        .is_some() {
        return Err("Ya existe un usuario con este número de identificación".to_string());
    }
    
    // Hash the password
    let password_hash = hash_password(&form.password).map_err(|e| e.to_string())?;
    
    // For simplicity, we're storing security questions/answers as JSON string
    // In production, these should also be properly encrypted
    let security_questions_json = serde_json::to_string(&form.security_questions)
        .map_err(|e| e.to_string())?;
    
    // Create the user first with placeholder values
    let user_id = db.create_user(&form).await.map_err(|e| e.to_string())?;
    
    // Now update with the hashed password and encrypted questions
    db.update_user_password(&form.identification_number, &password_hash, &security_questions_json)
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(serde_json::json!({
        "success": true,
        "message": "Usuario registrado exitosamente",
        "user_id": user_id
    }))
}

#[tauri::command]
pub async fn recover_password(state: State<'_, AppState>, request: PasswordRecoveryRequest) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    
    let user = db.get_user_by_identification(&request.identification_number)
        .await
        .map_err(|e| e.to_string())?;
    
    match user {
        Some(u) => {
            // Parse stored security questions
            let stored_questions: Vec<SecurityQuestion> = 
                serde_json::from_str(&u.security_questions_encrypted)
                    .map_err(|_| "Error al leer las preguntas de seguridad".to_string())?;
            
            // Check if the number of answers matches the number of questions
            if request.answers.len() != stored_questions.len() {
                return Err("Número incorrecto de respuestas".to_string());
            }
            
            // Compare answers (case-insensitive after trimming)
            for (i, answer) in request.answers.iter().enumerate() {
                let expected_answer = &stored_questions[i].answer;
                if answer.trim().to_uppercase() != expected_answer.trim().to_uppercase() {
                    return Err("Respuesta incorrecta".to_string());
                }
            }
            
            // Generate a temporary password or allow password reset
            Ok(serde_json::json!({
                "success": true,
                "message": "Verificación exitosa, puede restablecer su contraseña"
            }))
        },
        None => Err("Usuario no encontrado".to_string()),
    }
}

#[tauri::command]
pub async fn create_or_update_patient(state: State<'_, AppState>, form: NewPatientForm) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    
    // Validate identification number format if it's an Ecuadorian ID
    if form.identification_number.len() == 10 && form.identification_number.chars().all(|c| c.is_ascii_digit()) {
        if !validate_ecuadorian_id(&form.identification_number).map_err(|e| e.to_string())? {
            return Err("Número de identificación inválido".to_string());
        }
    }
    
    // Validate gender
    if !validate_gender(&form.gender) {
        return Err("Género no válido".to_string());
    }
    
    // Format data according to quality standards
    let mut formatted_form = form.clone();
    formatted_form.first_name = format_for_quality_standards(form.first_name);
    formatted_form.last_name = format_for_quality_standards(form.last_name);
    if let Some(phone) = &form.phone {
        formatted_form.phone = Some(format_for_quality_standards(phone.clone()));
    }
    if let Some(address) = &form.address {
        formatted_form.address = Some(format_for_quality_standards(address.clone()));
    }
    if let Some(city) = &form.city {
        formatted_form.city = Some(format_for_quality_standards(city.clone()));
    }
    if let Some(province) = &form.province {
        formatted_form.province = Some(format_for_quality_standards(province.clone()));
    }
    if let Some(nationality) = &form.nationality {
        formatted_form.nationality = Some(format_for_quality_standards(nationality.clone()));
    }
    if let Some(emergency_contact_name) = &form.emergency_contact_name {
        formatted_form.emergency_contact_name = Some(format_for_quality_standards(emergency_contact_name.clone()));
    }
    if let Some(emergency_contact_phone) = &form.emergency_contact_phone {
        formatted_form.emergency_contact_phone = Some(format_for_quality_standards(emergency_contact_phone.clone()));
    }
    if let Some(emergency_contact_relationship) = &form.emergency_contact_relationship {
        formatted_form.emergency_contact_relationship = Some(format_for_quality_standards(emergency_contact_relationship.clone()));
    }
    formatted_form.attending_physician = format_for_quality_standards(form.attending_physician);
    formatted_form.diagnosis = format_for_quality_standards(form.diagnosis);
    formatted_form.treatment = format_for_quality_standards(form.treatment);
    if let Some(vital_signs) = &form.vital_signs {
        formatted_form.vital_signs = Some(format_for_quality_standards(vital_signs.clone()));
    }
    if let Some(nurse_notes) = &form.nurse_notes {
        formatted_form.nurse_notes = Some(format_for_quality_standards(nurse_notes.clone()));
    }
    
    // Check if patient already exists
    let existing_patient = db.get_patient_by_identification(&formatted_form.identification_number)
        .await
        .map_err(|e| e.to_string())?;
    
    let patient_id = match existing_patient {
        Some(patient) => {
            // Update existing patient
            db.update_patient(patient.id, &formatted_form)
                .await
                .map_err(|e| e.to_string())?;
            patient.id
        },
        None => {
            // Create new patient
            db.create_patient(&formatted_form)
                .await
                .map_err(|e| e.to_string())?
        }
    };
    
    // Get the current user for the created_by field
    let current_user = state.current_user.lock().unwrap();
    let created_by = match current_user.as_ref() {
        Some(user) => &user.identification_number,
        None => return Err("Usuario no autenticado".to_string()),
    };
    
    // Create UCI record
    let patient_uuid = db.get_patient_by_identification(&formatted_form.identification_number)
        .await
        .map_err(|e| e.to_string())?
        .unwrap()
        .patient_uuid;
    
    let uci_record_id = db.create_uci_record(patient_id, patient_uuid, &formatted_form, created_by)
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(serde_json::json!({
        "success": true,
        "message": if existing_patient.is_some() { "Paciente actualizado y registro UCI creado exitosamente" } else { "Paciente registrado y registro UCI creado exitosamente" },
        "patient_id": patient_id,
        "uci_record_id": uci_record_id
    }))
}

#[tauri::command]
pub async fn get_all_patients_uci(state: State<'_, AppState>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    
    let records = db.get_all_uci_records()
        .await
        .map_err(|e| e.to_string())?;
    
    let mut result = Vec::new();
    for (uci_record, patient) in records {
        result.push(serde_json::json!({
            "uci_record": uci_record,
            "patient": patient
        }));
    }
    
    Ok(serde_json::json!({
        "success": true,
        "data": result
    }))
}

#[tauri::command]
pub async fn get_patients_by_month_year(state: State<'_, AppState>, year: i32, month: u32) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    
    let records = db.get_uci_records_by_month_year(year, month)
        .await
        .map_err(|e| e.to_string())?;
    
    let mut result = Vec::new();
    for (uci_record, patient) in records {
        result.push(serde_json::json!({
            "uci_record": uci_record,
            "patient": patient
        }));
    }
    
    Ok(serde_json::json!({
        "success": true,
        "data": result,
        "count": result.len()
    }))
}

#[tauri::command]
pub async fn get_variable_catalog(state: State<'_, AppState>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    
    let variables = db.get_variable_catalog()
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(serde_json::json!({
        "success": true,
        "data": variables
    }))
}

#[tauri::command]
pub async fn get_validation_matrix(state: State<'_, AppState>) -> Result<Value, String> {
    let db = state.db.lock().unwrap();
    
    let validations = db.get_validation_matrix()
        .await
        .map_err(|e| e.to_string())?;
    
    Ok(serde_json::json!({
        "success": true,
        "data": validations
    }))
}

#[tauri::command]
pub async fn export_data_to_external(state: State<'_, AppState>, request: ExportRequest) -> Result<Value, String> {
    use std::fs;
    use std::path::PathBuf;
    
    // Get the records for the specified month/year
    let db = state.db.lock().unwrap();
    let records = db.get_uci_records_by_month_year(request.year, request.month)
        .await
        .map_err(|e| e.to_string())?;
    
    if records.is_empty() {
        return Ok(serde_json::json!({
            "success": true,
            "message": "No hay datos para exportar en el periodo especificado",
            "exported_file": null
        }));
    }
    
    // Create the export filename
    let filename = format!("uci_{}_{}_{}.dneaisns", 
                          request.professional_id, 
                          request.year, 
                          format!("{:02}", request.month));
    
    // Determine the downloads directory
    let mut download_path = dirs::download_dir().unwrap_or_else(|| {
        std::env::current_dir().unwrap()
    });
    download_path.push(&filename);
    
    // Create a new database connection for the export (unencrypted)
    let export_db_url = format!("sqlite:{}", download_path.to_string_lossy());
    let export_db = Database::new(&export_db_url).await.map_err(|e| e.to_string())?;
    
    // Copy the data to the export database
    for (uci_record, patient) in &records {
        // Insert patient if not exists
        if export_db.get_patient_by_identification(&patient.identification_number)
            .await
            .map_err(|e| e.to_string())?
            .is_none() {
            let new_patient_form = NewPatientForm {
                identification_number: patient.identification_number.clone(),
                first_name: patient.first_name.clone(),
                last_name: patient.last_name.clone(),
                birth_date: patient.birth_date.map(|d| d.format("%Y-%m-%d").to_string()),
                gender: patient.gender.clone(),
                phone: patient.phone.clone(),
                address: patient.address.clone(),
                city: patient.city.clone(),
                province: patient.province.clone(),
                nationality: patient.nationality.clone(),
                emergency_contact_name: patient.emergency_contact_name.clone(),
                emergency_contact_phone: patient.emergency_contact_phone.clone(),
                emergency_contact_relationship: patient.emergency_contact_relationship.clone(),
                // These UCI-specific fields won't be accurate for the patient record
                admission_date: uci_record.admission_date.format("%Y-%m-%dT%H:%M").to_string(),
                attending_physician: uci_record.attending_physician.clone(),
                diagnosis: uci_record.diagnosis.clone(),
                treatment: uci_record.treatment.clone(),
                vital_signs: uci_record.vital_signs.clone(),
                nurse_notes: uci_record.nurse_notes.clone(),
            };
            export_db.create_patient(&new_patient_form).await.map_err(|e| e.to_string())?;
        }
        
        // Insert UCI record
        // First get the patient ID in the export DB
        let export_patient = export_db.get_patient_by_identification(&patient.identification_number)
            .await
            .map_err(|e| e.to_string())?
            .unwrap();
        
        export_db.create_uci_record(
            export_patient.id,
            export_patient.patient_uuid,
            &NewPatientForm {
                identification_number: patient.identification_number.clone(),
                first_name: patient.first_name.clone(),
                last_name: patient.last_name.clone(),
                birth_date: patient.birth_date.map(|d| d.format("%Y-%m-%d").to_string()),
                gender: patient.gender.clone(),
                phone: patient.phone.clone(),
                address: patient.address.clone(),
                city: patient.city.clone(),
                province: patient.province.clone(),
                nationality: patient.nationality.clone(),
                emergency_contact_name: patient.emergency_contact_name.clone(),
                emergency_contact_phone: patient.emergency_contact_phone.clone(),
                emergency_contact_relationship: patient.emergency_contact_relationship.clone(),
                admission_date: uci_record.admission_date.format("%Y-%m-%dT%H:%M").to_string(),
                attending_physician: uci_record.attending_physician.clone(),
                diagnosis: uci_record.diagnosis.clone(),
                treatment: uci_record.treatment.clone(),
                vital_signs: uci_record.vital_signs.clone(),
                nurse_notes: uci_record.nurse_notes.clone(),
            },
            &uci_record.created_by
        ).await.map_err(|e| e.to_string())?;
    }
    
    Ok(serde_json::json!({
        "success": true,
        "message": "Datos exportados exitosamente",
        "exported_file": download_path.to_string_lossy().to_string()
    }))
}