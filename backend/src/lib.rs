pub mod auth;
pub mod config;
pub mod db;
pub mod models;
pub mod routes;
pub mod system;
#[path = "lib/tiktok.rs"]
pub mod tiktok;

use auth::{current_user, extract_bearer};
use axum::{
    Router,
    body::{Body, HttpBody},
    extract::{Request, State},
    http::{HeaderValue, Method, header},
    middleware::{self, Next},
    response::Response,
};
use config::AppConfig;
use db::Database;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tower_http::{
    cors::{AllowOrigin, CorsLayer},
    services::ServeDir,
    trace::TraceLayer,
};

#[derive(Clone)]
pub struct AppState {
    pub config: AppConfig,
    pub db: Database,
    pub started_at: Instant,
}

pub fn build_app(state: Arc<AppState>) -> Router {
    let frontend_dist = PathBuf::from(&state.config.frontend_dist);
    let dist_images = frontend_dist.join("images");
    let static_images = state.config.frontend_static_images_dir();

    let allowed_origins: Vec<HeaderValue> = state
        .config
        .cors_allowed_origins
        .iter()
        .filter_map(|origin| match HeaderValue::from_str(origin) {
            Ok(v) => Some(v),
            Err(err) => {
                tracing::warn!("Ignoring invalid CORS origin '{origin}': {err}");
                None
            }
        })
        .collect();

    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list(allowed_origins))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT])
        .allow_credentials(true);

    routes::build_router()
        .nest_service("/_app", ServeDir::new(frontend_dist.join("_app")))
        .nest_service(
            "/images",
            ServeDir::new(&dist_images).fallback(ServeDir::new(&static_images)),
        )
        .nest_service(
            "/assets",
            ServeDir::new(&dist_images).fallback(ServeDir::new(&static_images)),
        )
        .fallback(routes::pages::fallback_handler)
        .layer(middleware::from_fn_with_state(
            state.clone(),
            log_api_requests,
        ))
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn log_api_requests(
    State(state): State<Arc<AppState>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let path = req.uri().path().to_string();
    let method = req.method().as_str().to_string();

    let should_log = (path == "/api/stats"
        || path == "/health"
        || path.starts_with("/api/auth/")
        || path.starts_with("/api/keys")
        || path.starts_with("/api/profile")
        || path.starts_with("/api/docs/")
        || path.starts_with("/api/changelogs")
        || path.starts_with("/api/downloader/"))
        && !path.starts_with("/api/admin/overview");

    let username = if should_log {
        if let Some(bearer) = extract_bearer(req.headers()) {
            state
                .db
                .touch_api_key(&bearer)
                .await
                .unwrap_or_else(|| "invalid_key".to_string())
        } else if let Some(user) = current_user(&state, req.headers()).await {
            user.username
        } else {
            "guest".to_string()
        }
    } else {
        String::new()
    };

    let started = Instant::now();
    let response = next.run(req).await;
    let duration_ms = started.elapsed().as_millis();

    if should_log {
        let status_code = response.status().as_u16();
        let bytes = response
            .headers()
            .get(header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|s| s.parse::<usize>().ok())
            .or_else(|| response.body().size_hint().exact().map(|n| n as usize))
            .unwrap_or(0);
        state
            .db
            .insert_request_log(&method, &path, &username, status_code, duration_ms, bytes)
            .await;
    }

    response
}
