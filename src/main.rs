mod app_state;
mod cnc_api;
mod config;
mod models;
mod routes;

use app_state::AppState;
use axum::{routing::get, Router};
use cnc_api::CncClient;
use config::Config;
use routes::ApiDoc;
use std::sync::Arc;
use std::time::Duration;
use std::error::Error; // <-- ADD THIS LINE
use tokio::sync::RwLock;
use tower_http::cors::{Any, CorsLayer};
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error + Send + Sync>> { // It's good practice to update main's error type too
    let config = Config::from_env().expect("Failed to load configuration");

    let app_state = AppState {
        cnc_client: Arc::new(RwLock::new(CncClient::new(config))),
        alarm_cache: Arc::new(RwLock::new(Vec::new())),
        device_cache: Arc::new(RwLock::new(Vec::new())),
    };

    // --- Background Caching Task ---
    let state_clone = app_state.clone();
    tokio::spawn(async move {
        loop {
            println!("\nBackground task: Starting data refresh...");
            let login_successful;
            {
                let mut client = state_clone.cnc_client.write().await;
                if let Err(e) = client.login().await {
                    eprintln!("Background login failed: {}. Retrying in 60 seconds.", e);
                    login_successful = false;
                } else {
                    println!("Background login successful.");
                    login_successful = true;
                }
            }

            if login_successful {
                let client = state_clone.cnc_client.read().await;
                
                match client.fetch_all_alarms().await {
                    Ok(alarms) => {
                        let mut cache = state_clone.alarm_cache.write().await;
                        *cache = alarms;
                        println!("✅ Alarm cache updated successfully.");
                    }
                    Err(e) => eprintln!("🔥 Failed to refresh alarm cache: {}", e),
                }

                match client.fetch_all_inventory().await {
                    Ok(devices) => {
                        let mut cache = state_clone.device_cache.write().await;
                        *cache = devices;
                        println!("✅ Device cache updated successfully.");
                    }
                    Err(e) => eprintln!("🔥 Failed to refresh device cache: {}", e),
                }
            }
            
            println!("Background task: Sleeping for 5 minutes before next refresh.");
            tokio::time::sleep(Duration::from_secs(300)).await;
        }
    });

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/api/alarms", get(routes::get_active_alarms))
        .route("/api/inventory/devices", get(routes::get_all_devices))
        .with_state(app_state)
        .layer(CorsLayer::new().allow_origin(Any).allow_methods(Any));

    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    println!("🚀 Server listening on {}", listener.local_addr().unwrap());
    axum::serve(listener, app).await.unwrap();

    Ok(())
}
