mod error;
mod models;
mod routes;
mod state;
mod supabase;

use std::net::SocketAddr;

use axum::http::{header, HeaderValue, Method};
use tokio::net::TcpListener;
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;
use tracing::info;
use tracing_subscriber::EnvFilter;

use crate::state::AppState;

#[tokio::main]
async fn main() {
    init_tracing();

    let state = AppState::new();
    let auth_mode = state.auth_mode().to_string();
    let cors = build_cors_layer();

    let app = routes::router(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let port: u16 = std::env::var("COREPAIR_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8787);
    let addr = SocketAddr::from(([0, 0, 0, 0], port));

    let listener = TcpListener::bind(addr)
        .await
        .expect("failed to bind TCP listener");

    info!("corepair-server listening on http://{addr}");
    info!("mobile:  http://{addr}/mobile");
    info!("health:  http://{addr}/health");
    info!("info:    http://{addr}/info");
    info!("mcp:     http://{addr}/mcp");
    info!("ws:      ws://{addr}/ws");
    info!("auth mode: {}", auth_mode);

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .expect("server error");
}

fn init_tracing() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new("info,tower_http=info,axum::rejection=trace,corepair_server=debug")
    });
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_target(false)
        .compact()
        .init();
}

fn build_cors_layer() -> CorsLayer {
    // Default: permissive for local/mobile MVP.
    // Optional: set COREPAIR_CORS_ORIGINS to a comma-separated list of origins.
    // Use "*" (or leave unset) for permissive mode.
    let origins_raw = std::env::var("COREPAIR_CORS_ORIGINS").ok();
    let origins = origins_raw
        .as_deref()
        .map(|v| {
            v.split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
        })
        .filter(|v| !v.is_empty());

    let base = CorsLayer::new()
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::DELETE,
            Method::OPTIONS,
            Method::PUT,
            Method::PATCH,
        ])
        .allow_headers([
            header::AUTHORIZATION,
            header::CONTENT_TYPE,
            header::ACCEPT,
            header::ORIGIN,
        ])
        .max_age(std::time::Duration::from_secs(600));

    match origins {
        Some(list) => {
            if list.iter().any(|o| o == "*") {
                info!("CORS mode: permissive (* from COREPAIR_CORS_ORIGINS)");
                return base.allow_origin(Any);
            }
            let mut parsed: Vec<HeaderValue> = Vec::new();
            for origin in list {
                match origin.parse::<HeaderValue>() {
                    Ok(value) => parsed.push(value),
                    Err(_) => {
                        tracing::warn!("Ignoring invalid COREPAIR_CORS_ORIGINS entry: {}", origin)
                    }
                }
            }
            if parsed.is_empty() {
                tracing::warn!("COREPAIR_CORS_ORIGINS was set but no valid origins parsed; falling back to permissive CORS");
                base.allow_origin(Any)
            } else {
                info!("CORS allowlist enabled ({} origin(s))", parsed.len());
                base.allow_origin(parsed)
            }
        }
        None => {
            info!("CORS mode: permissive (default)");
            base.allow_origin(Any)
        }
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{signal, SignalKind};
        if let Ok(mut sigterm) = signal(SignalKind::terminate()) {
            sigterm.recv().await;
        } else {
            std::future::pending::<()>().await;
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }

    info!("shutdown signal received");
}
