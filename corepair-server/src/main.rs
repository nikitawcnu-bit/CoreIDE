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
use tracing::{info, warn};
use tracing_subscriber::EnvFilter;

use crate::state::AppState;

const DEFAULT_PORT: u16 = 8787;

#[derive(Debug, Clone)]
struct ServerConfig {
    port: u16,
    cors_origins: Option<Vec<String>>,
}

impl ServerConfig {
    fn from_env() -> Self {
        Self {
            port: read_port_from_env("COREPAIR_PORT", DEFAULT_PORT),
            cors_origins: read_cors_origins_from_env("COREPAIR_CORS_ORIGINS"),
        }
    }
}

#[tokio::main]
async fn main() {
    init_tracing();

    let config = ServerConfig::from_env();
    let state = AppState::new();
    let auth_mode = state.auth_mode().to_string();
    let supabase_configured = state.supabase_configured();
    let cors = build_cors_layer(config.cors_origins.as_deref());

    let app = routes::router(state)
        .layer(cors)
        .layer(TraceLayer::new_for_http());

    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    let listener = match TcpListener::bind(addr).await {
        Ok(listener) => listener,
        Err(err) => {
            tracing::error!("failed to bind TCP listener on {}: {}", addr, err);
            std::process::exit(1);
        }
    };

    // Log only non-sensitive runtime configuration.
    info!("corepair-server listening on http://{addr}");
    info!("mobile:  http://{addr}/mobile");
    info!("health:  http://{addr}/health");
    info!("info:    http://{addr}/info");
    info!("mcp:     http://{addr}/mcp");
    info!("ws:      ws://{addr}/ws");
    info!(
        "auth mode: {} (supabase_configured={})",
        auth_mode, supabase_configured
    );

    if let Err(err) = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        tracing::error!("server error: {}", err);
        std::process::exit(1);
    }

    info!("server stopped");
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

fn read_port_from_env(var_name: &str, default: u16) -> u16 {
    let Some(raw) = std::env::var(var_name).ok() else {
        return default;
    };
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        warn!("{var_name} is set but empty; using default port {default}");
        return default;
    }
    match trimmed.parse::<u16>() {
        Ok(0) => {
            warn!("{var_name}=0 is not allowed; using default port {default}");
            default
        }
        Ok(port) => port,
        Err(_) => {
            warn!("{var_name} has invalid value; using default port {default}");
            default
        }
    }
}

fn read_cors_origins_from_env(var_name: &str) -> Option<Vec<String>> {
    let raw = std::env::var(var_name).ok()?;
    let origins: Vec<String> = raw
        .split(',')
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .map(|s| s.to_string())
        .collect();
    if origins.is_empty() {
        warn!("{var_name} is set but contains no usable origins; falling back to permissive CORS");
        None
    } else {
        Some(origins)
    }
}

fn build_cors_layer(origins: Option<&[String]>) -> CorsLayer {
    // Default: permissive for local/mobile MVP.
    // Optional: COREPAIR_CORS_ORIGINS can be a comma-separated allowlist.
    // Use "*" to explicitly request permissive mode.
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

    let Some(origins) = origins else {
        info!("CORS mode: permissive (default)");
        return base.allow_origin(Any);
    };

    if origins.iter().any(|o| o == "*") {
        info!("CORS mode: permissive (* configured)");
        return base.allow_origin(Any);
    }

    let mut parsed: Vec<HeaderValue> = Vec::new();
    for origin in origins {
        // Do not reflect arbitrary invalid values; ignore them.
        match HeaderValue::from_str(origin) {
            Ok(value) => parsed.push(value),
            Err(_) => warn!("Ignoring invalid CORS origin entry"),
        }
    }

    if parsed.is_empty() {
        warn!("CORS allowlist contained no valid origins; falling back to permissive CORS");
        base.allow_origin(Any)
    } else {
        info!("CORS allowlist enabled ({} origin(s))", parsed.len());
        base.allow_origin(parsed)
    }
}

async fn shutdown_signal() {
    let ctrl_c = async {
        match tokio::signal::ctrl_c().await {
            Ok(()) => {}
            Err(err) => {
                warn!("failed to install Ctrl+C handler: {}", err);
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(unix)]
    let terminate = async {
        use tokio::signal::unix::{signal, SignalKind};
        match signal(SignalKind::terminate()) {
            Ok(mut sigterm) => {
                sigterm.recv().await;
            }
            Err(err) => {
                warn!("failed to install SIGTERM handler: {}", err);
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {
            info!("shutdown signal received (ctrl_c)");
        },
        _ = terminate => {
            info!("shutdown signal received (terminate)");
        },
    }

    // Axum/hyper will stop accepting new connections and graceful-shutdown will
    // let in-flight requests finish. WebSocket connections are closed by the
    // ws handler on socket/task end when the server stops.
    info!("starting graceful shutdown");
}
