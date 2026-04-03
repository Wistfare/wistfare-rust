//! Axum-based HTTP server for running Wistfare functions inside containers.

use std::future::Future;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::{Deserialize, Serialize};

use crate::context::Context;

/// Type alias for the handler function.
///
/// Takes a `Context` and a JSON input value, returns a JSON result.
pub type HandlerFn = Arc<
    dyn Fn(Context, serde_json::Value) -> Pin<Box<dyn Future<Output = serde_json::Value> + Send>>
        + Send
        + Sync,
>;

/// Type alias for the on-start hook.
pub type OnStartFn = Arc<
    dyn Fn() -> Pin<Box<dyn Future<Output = Box<dyn std::any::Any + Send + Sync>> + Send>>
        + Send
        + Sync,
>;

/// Configuration for the runner server.
pub struct RunnerConfig {
    /// The handler function to invoke on requests.
    pub handler: HandlerFn,
    /// Optional on-start hook that runs once on boot.
    pub on_start: Option<OnStartFn>,
    /// Port to listen on. Defaults to PORT env var or 8080.
    pub port: Option<u16>,
}

#[derive(Clone)]
struct AppState {
    handler: HandlerFn,
}

#[derive(Deserialize)]
struct InvokeRequest {
    #[serde(default)]
    input: serde_json::Value,
    #[serde(default)]
    function_id: Option<String>,
    #[serde(default)]
    invocation_id: Option<String>,
    #[serde(default)]
    timeout: Option<u32>,
}

#[derive(Serialize)]
struct InvokeResponse {
    result: serde_json::Value,
}

#[derive(Serialize)]
struct HealthResponse {
    status: String,
}

#[derive(Serialize)]
struct ErrorResponse {
    error: String,
}

/// Start the function runner HTTP server.
///
/// - `POST /` or `POST /invoke`: invoke the handler with JSON body.
/// - `GET /health`: health check (returns 200).
///
/// The on-start hook runs once before the server starts accepting traffic.
pub async fn start_server(config: RunnerConfig) -> std::io::Result<()> {
    let port = config.port.unwrap_or_else(|| {
        std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(8080)
    });

    // Run on-start hook once before accepting traffic.
    if let Some(on_start) = &config.on_start {
        let _result = on_start().await;
        // The on-start result can be captured by the handler closure.
    }

    let state = AppState {
        handler: config.handler,
    };

    let app = Router::new()
        .route("/", post(handle_invoke))
        .route("/invoke", post(handle_invoke))
        .route("/health", get(handle_health))
        .with_state(state);

    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    eprintln!("[wistfare] runner listening on port {}", port);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn handle_health() -> impl IntoResponse {
    Json(HealthResponse {
        status: "ok".to_string(),
    })
}

async fn handle_invoke(
    State(state): State<AppState>,
    Json(payload): Json<InvokeRequest>,
) -> impl IntoResponse {
    let function_id = payload
        .function_id
        .unwrap_or_else(|| std::env::var("WISTFARE_FUNCTION_ID").unwrap_or_default());

    let invocation_id = payload
        .invocation_id
        .unwrap_or_else(|| uuid_v4());

    let mut ctx = Context::new(function_id, invocation_id);
    ctx.container_id = std::env::var("WISTFARE_CONTAINER_ID").unwrap_or_default();
    ctx.timeout = payload.timeout.unwrap_or(300);
    ctx.env = std::env::vars().collect();

    let result = (state.handler)(ctx, payload.input).await;

    (
        StatusCode::OK,
        Json(InvokeResponse { result }),
    )
}

/// Generate a simple UUID v4 without pulling in the uuid crate.
fn uuid_v4() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let t = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    format!("{:032x}", t)
}
