mod auth;
mod constants;
mod dashboard_auth;
mod logging;
mod lua_runtime;
mod models;
mod net;
mod pathfinding;
mod protocol;
mod session;
mod web;
mod world;

use std::{path::PathBuf, sync::Arc};

use logging::{EventHub, Logger};
use session::SessionManager;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_hub = Arc::new(EventHub::new(2048));
    let logger = Logger::new(event_hub.clone());
    let session_manager = SessionManager::new(logger.clone());
    let data_dir = std::env::var("MOONLIGHT_DATA_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(env!("CARGO_MANIFEST_DIR")));
    std::fs::create_dir_all(&data_dir)?;
    let user_path = data_dir.join("user.json");
    let dashboard_auth = dashboard_auth::DashboardAuthManager::new(user_path)?;
    let app_state = web::AppState::new(session_manager, logger.clone(), event_hub, dashboard_auth);
    let app = web::router(app_state.clone());

    let bind_addr = std::env::var("PORT")
        .map(|p| format!("0.0.0.0:{p}"))
        .unwrap_or_else(|_| constants::network::dashboard_bind_addr().to_string());
    logger.state(None, format!("dashboard listening on http://{bind_addr}"));

    let listener = tokio::net::TcpListener::bind(&bind_addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
