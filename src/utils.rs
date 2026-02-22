use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use bip39::{Mnemonic, Language, MnemonicType};
use rand::rngs::OsRng;
use regex::Regex;
use validator::{Validate, ValidationError};
use anyhow::Result;
use std::collections::HashMap;

// Password hashing utilities
pub fn hash_password(password: &str) -> Result<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();
    let hash = argon2.hash_password(password.as_bytes(), &salt)?;
    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
    let parsed_hash = PasswordHash::new(hash)?;
    Ok(Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok())
}

// Seed phrase generation and recovery
pub fn generate_seed_phrase() -> String {
    let mnemonic = Mnemonic::new(MnemonicType::Words12, Language::English);
    mnemonic.to_string()
}

pub fn validate_seed_phrase(seed_phrase: &str) -> bool {
    Mnemonic::from_phrase(seed_phrase, Language::English).is_ok()
}

// Ecuadorian ID validation
pub fn validate_ecuadorian_id(id: &str) -> Result<bool> {
    if id.len() != 10 || !id.chars().all(|c| c.is_ascii_digit()) {
        return Ok(false);
    }

    let digits: Vec<u8> = id
        .chars()
        .map(|c| c.to_digit(10).unwrap() as u8)
        .collect();

    let coefficients = [2, 1, 2, 1, 2, 1, 2, 1, 2];
    let mut sum = 0;

    for i in 0..9 {
        let mut digit = digits[i] * coefficients[i];
        if digit > 9 {
            digit -= 9;
        }
        sum += digit;
    }

    let check_digit = if sum % 10 == 0 {
        0
    } else {
        10 - (sum % 10)
    };

    Ok(check_digit == digits[9])
}

// Data transformation utilities
pub fn to_uppercase_with_trim(input: Option<String>) -> Option<String> {
    input.map(|s| s.trim().to_uppercase())
}

pub fn to_uppercase(input: String) -> String {
    input.trim().to_uppercase()
}

// Validation utilities
pub fn validate_required_field(value: &Option<String>, field_name: &str) -> Result<(), ValidationError> {
    match value {
        Some(val) if !val.trim().is_empty() => Ok(()),
        _ => Err(ValidationError::new(&format!("{} is required", field_name))),
    }
}

pub fn validate_email_format(email: &str) -> Result<(), ValidationError> {
    let email_regex = Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();
    if email_regex.is_match(email) {
        Ok(())
    } else {
        Err(ValidationError::new("Invalid email format"))
    }
}

pub fn validate_phone_format(phone: &str) -> Result<(), ValidationError> {
    let phone_regex = Regex::new(r"^\+?[0-9]{10,15}$").unwrap();
    if phone_regex.is_match(phone) {
        Ok(())
    } else {
        Err(ValidationError::new("Invalid phone format"))
    }
}

// Generic validation based on variable catalog
pub fn validate_field_value(value: &str, var_type: &str, validation_rules: Option<&str>) -> Result<bool> {
    match var_type {
        "text" => {
            if let Some(rules) = validation_rules {
                // Check if the value matches the validation rules pattern
                if let Ok(regex) = Regex::new(rules) {
                    Ok(regex.is_match(value))
                } else {
                    Ok(true) // If invalid regex, consider valid to avoid system crashes
                }
            } else {
                Ok(!value.trim().is_empty()) // Non-empty for text fields
            }
        },
        "email" => {
            let email_regex = Regex::new(r"^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$").unwrap();
            Ok(email_regex.is_match(value))
        },
        "phone" => {
            let phone_regex = Regex::new(r"^\+?[0-9]{10,15}$").unwrap();
            Ok(phone_regex.is_match(value))
        },
        "numeric" => {
            if let Ok(_) = value.parse::<f64>() {
                if let Some(rules) = validation_rules {
                    // Validation rules for numeric might include min/max values
                    // Format: "min:max" like "0:100"
                    let parts: Vec<&str> = rules.split(':').collect();
                    if parts.len() == 2 {
                        if let (Ok(min), Ok(max)) = (parts[0].parse::<f64>(), parts[1].parse::<f64>()) {
                            let val = value.parse::<f64>().unwrap();
                            Ok(val >= min && val <= max)
                        } else {
                            Ok(true) // Invalid min/max values
                        }
                    } else {
                        Ok(true) // No range specified
                    }
                } else {
                    Ok(true) // Valid number without additional rules
                }
            } else {
                Ok(false) // Not a valid number
            }
        },
        "date" => {
            // Validate date format YYYY-MM-DD
            let date_regex = Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap();
            if date_regex.is_match(value) {
                // Additional validation could parse the date
                Ok(true)
            } else {
                Ok(false)
            }
        },
        _ => Ok(true), // Unknown type, accept as valid
    }
}

// Quality data validation functions
pub fn validate_gender(gender: &str) -> bool {
    let valid_genders = ["M", "F", "MALE", "FEMALE", "OTRO", "OTHER"];
    valid_genders.contains(&gender.to_uppercase().as_str())
}

pub fn validate_role(role: &str) -> bool {
    let valid_roles = ["ENFERMERIA", "ENFERMERIA RURAL", "AUXILIAR DE ENFERMERIA", "NURSING", "RURAL NURSING", "NURSING ASSISTANT"];
    valid_roles.contains(&role.to_uppercase().as_str())
}

// Data consistency checks
pub fn check_data_consistency(data: &HashMap<String, String>) -> Vec<String> {
    let mut errors = Vec::new();
    
    // Example consistency checks
    if let Some(birth_date) = data.get("birth_date") {
        if let Some(admission_date) = data.get("admission_date") {
            // Check if birth date is before admission date
            if birth_date > admission_date {
                errors.push("Birth date cannot be after admission date".to_string());
            }
        }
    }
    
    errors
}

// Format data according to quality standards
pub fn format_for_quality_standards(input: String) -> String {
    // Remove extra whitespaces and convert to uppercase
    let formatted = input.trim().to_uppercase();
    
    // Additional formatting based on standards could go here
    formatted
}