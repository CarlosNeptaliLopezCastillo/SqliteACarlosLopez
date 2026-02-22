#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::sync::Arc;
use tauri::Manager;
use tokio::sync::Mutex;

mod models;
mod database;
mod utils;
mod handlers;
mod api;

use database::Database;
use handlers::{AppState, login_user, register_user, recover_password, create_or_update_patient, get_all_patients_uci, get_patients_by_month_year, get_variable_catalog, get_validation_matrix, export_data_to_external};

const DATABASE_URL: &str = "sqlite:data.db";

fn main() -> Result<(), Box<dyn std::error::Error>> {
    tauri::Builder::default()
        .setup(|app| {
            // Initialize the database
            let rt = tokio::runtime::Runtime::new().unwrap();
            let db = rt.block_on(async {
                Database::new(DATABASE_URL).await.unwrap()
            });

            // Create shared state
            let app_state = AppState {
                db: std::sync::Mutex::new(db),
                current_user: std::sync::Mutex::new(None),
            };

            // Manage the state
            app.manage(app_state);

            // Start the API server in a separate thread
            let db_clone = app.state::<AppState>().db.lock().unwrap().clone();
            let db_arc = Arc::new(Mutex::new(db_clone));
            
            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(async {
                    if let Err(e) = api::start_api_server(8080, db_arc).await {
                        eprintln!("Failed to start API server: {}", e);
                    }
                });
            });

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            login_user,
            register_user,
            recover_password,
            create_or_update_patient,
            get_all_patients_uci,
            get_patients_by_month_year,
            get_variable_catalog,
            get_validation_matrix,
            export_data_to_external
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");

    Ok(())
}