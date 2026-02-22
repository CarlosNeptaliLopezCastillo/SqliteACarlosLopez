use tokio::net::TcpListener;
use tokio::signal;
use std::sync::Arc;
use tauri::State;
use sqlx::SqlitePool;
use serde_json::Value;
use warp::Filter;

use crate::{
    models::*,
    database::Database,
    handlers::{AppState, get_all_patients_uci, get_patients_by_month_year, get_variable_catalog, get_validation_matrix},
};

// Define API routes using Warp
pub fn api_routes(
    db_state: Arc<tokio::sync::Mutex<Database>>
) -> impl Filter<Extract = impl warp::Reply, Error = warp::Rejection> + Clone {
    let db_filter = warp::any().map(move || db_state.clone());
    
    // GET /api/patients - Get all patients with UCI records
    let get_patients = warp::get()
        .and(warp::path!("api" / "patients"))
        .and(db_filter.clone())
        .and_then(get_patients_handler);
    
    // GET /api/patients/:year/:month - Get patients by month and year
    let get_patients_by_period = warp::get()
        .and(warp::path!("api" / "patients" / i32 / u32))
        .and(db_filter.clone())
        .and_then(get_patients_by_period_handler);
    
    // GET /api/variables - Get variable catalog
    let get_variables = warp::get()
        .and(warp::path!("api" / "variables"))
        .and(db_filter.clone())
        .and_then(get_variables_handler);
    
    // GET /api/validations - Get validation matrix
    let get_validations = warp::get()
        .and(warp::path!("api" / "validations"))
        .and(db_filter.clone())
        .and_then(get_validations_handler);
    
    // Combine all routes
    get_patients
        .or(get_patients_by_period)
        .or(get_variables)
        .or(get_validations)
}

// Handler for getting all patients
async fn get_patients_handler(
    db_state: Arc<tokio::sync::Mutex<Database>>
) -> Result<impl warp::Reply, warp::Rejection> {
    let db = db_state.lock().await;
    
    match crate::handlers::get_all_patients_uci(
        State::from(std::sync::Mutex::new(AppState {
            db: std::sync::Mutex::new((*db).clone()),
            current_user: std::sync::Mutex::new(None),
        }))
    ).await {
        Ok(result) => Ok(warp::reply::json(&result)),
        Err(e) => Ok(warp::reply::with_status(
            warp::reply::json(&serde_json::json!({"error": e})),
            warp::http::StatusCode::INTERNAL_SERVER_ERROR,
        )),
    }
}

// Handler for getting patients by period
async fn get_patients_by_period_handler(
    year: i32,
    month: u32,
    db_state: Arc<tokio::sync::Mutex<Database>>
) -> Result<impl warp::Reply, warp::Rejection> {
    let db = db_state.lock().await;
    
    match crate::handlers::get_patients_by_month_year(
        State::from(std::sync::Mutex::new(AppState {
            db: std::sync::Mutex::new((*db).clone()),
            current_user: std::sync::Mutex::new(None),
        })),
        year,
        month
    ).await {
        Ok(result) => Ok(warp::reply::json(&result)),
        Err(e) => Ok(warp::reply::with_status(
            warp::reply::json(&serde_json::json!({"error": e})),
            warp::http::StatusCode::INTERNAL_SERVER_ERROR,
        )),
    }
}

// Handler for getting variable catalog
async fn get_variables_handler(
    db_state: Arc<tokio::sync::Mutex<Database>>
) -> Result<impl warp::Reply, warp::Rejection> {
    let db = db_state.lock().await;
    
    match crate::handlers::get_variable_catalog(
        State::from(std::sync::Mutex::new(AppState {
            db: std::sync::Mutex::new((*db).clone()),
            current_user: std::sync::Mutex::new(None),
        }))
    ).await {
        Ok(result) => Ok(warp::reply::json(&result)),
        Err(e) => Ok(warp::reply::with_status(
            warp::reply::json(&serde_json::json!({"error": e})),
            warp::http::StatusCode::INTERNAL_SERVER_ERROR,
        )),
    }
}

// Handler for getting validation matrix
async fn get_validations_handler(
    db_state: Arc<tokio::sync::Mutex<Database>>
) -> Result<impl warp::Reply, warp::Rejection> {
    let db = db_state.lock().await;
    
    match crate::handlers::get_validation_matrix(
        State::from(std::sync::Mutex::new(AppState {
            db: std::sync::Mutex::new((*db).clone()),
            current_user: std::sync::Mutex::new(None),
        }))
    ).await {
        Ok(result) => Ok(warp::reply::json(&result)),
        Err(e) => Ok(warp::reply::with_status(
            warp::reply::json(&serde_json::json!({"error": e})),
            warp::http::StatusCode::INTERNAL_SERVER_ERROR,
        )),
    }
}

// Function to start the HTTP server in a separate thread
pub async fn start_api_server(port: u16, db: Arc<tokio::sync::Mutex<Database>>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let addr = ([127, 0, 0, 1], port).into();
    let listener = TcpListener::bind(addr).await?;
    
    println!("API server starting on http://{}", addr);
    
    let routes = api_routes(db);
    
    // Spawn the server task
    tokio::spawn(async move {
        warp::serve(routes)
            .run_with_graceful_shutdown(
                listener,
                shutdown_signal(),
            )
            .await;
    });
    
    Ok(())
}

// Signal handler for graceful shutdown
async fn shutdown_signal() {
    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("Failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("Failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    println!("Shutting down API server...");
}