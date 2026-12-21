use axum::Json;
use chrono::Utc;

use crate::models::{HealthResponse, VersionResponse};

pub async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        service: "corepair-server".to_string(),
        time: Utc::now(),
    })
}

pub async fn version() -> Json<VersionResponse> {
    Json(VersionResponse {
        name: "corepair-server".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    })
}
