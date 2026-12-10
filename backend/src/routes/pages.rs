use crate::AppState;
use crate::auth::current_user;
use axum::{
    Json, Router,
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, Method, StatusCode, Uri},
    response::{Html, IntoResponse, Redirect, Response},
    routing::get,
};
use serde_json::json;
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::services::ServeDir;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        // Public pages
        .route("/", get(public_page_handler))
        .route("/endpoints", get(public_page_handler))
        .route("/endpoints/{slug}", get(public_page_handler))
        .route("/changelogs", get(public_page_handler))
        .route("/changelogs/{slug}", get(public_page_handler))
        // Guest-only pages (logged-in users redirect to /docs)
        .route("/login", get(guest_page_handler))
        .route("/register", get(guest_page_handler))
        // Authenticated user pages
        .route("/docs", get(user_page_handler))
        .route("/profile", get(user_page_handler))
        .route("/playground", get(user_page_handler))
        // Admin-only pages
        .route("/admin", get(admin_page_handler))
        .route("/admin/users", get(admin_page_handler))
        .route("/admin/endpoints", get(admin_page_handler))
        .route("/admin/keys", get(admin_page_handler))
        .route("/admin/changelogs", get(admin_page_handler))
        .route("/admin/docs", get(admin_page_handler))
        .route("/admin/logs", get(admin_page_handler))
        .route("/admin/settings", get(admin_page_handler))
        .route("/admin/monitoring", get(admin_page_handler))
        .route("/admin/backup", get(admin_page_handler))
}

async fn public_page_handler(State(state): State<Arc<AppState>>) -> Response {
    serve_spa_shell(&state, StatusCode::OK).await
}

async fn guest_page_handler(State(state): State<Arc<AppState>>, headers: HeaderMap) -> Response {
    if current_user(&state, &headers).await.is_some() {
        return Redirect::to("/docs").into_response();
    }
    serve_spa_shell(&state, StatusCode::OK).await
}

async fn user_page_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    match current_user(&state, &headers).await {
        Some(_) => serve_spa_shell(&state, StatusCode::OK).await,
        None => Redirect::to(&format!("/login?next={}", uri.path())).into_response(),
    }
}

async fn admin_page_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    uri: Uri,
) -> Response {
    match current_user(&state, &headers).await {
        Some(user) if user.role == "admin" => serve_spa_shell(&state, StatusCode::OK).await,
        Some(_) => Redirect::to("/docs?error=admin_only").into_response(),
        None => Redirect::to(&format!("/login?next={}", uri.path())).into_response(),
    }
}

pub async fn fallback_handler(State(state): State<Arc<AppState>>, req: Request<Body>) -> Response {
    let path = req.uri().path();
    if path == "/api" || path.starts_with("/api/") {
        return (
            StatusCode::NOT_FOUND,
            Json(json!({
                "success": false,
                "message": "Endpoint tidak ditemukan"
            })),
        )
            .into_response();
    }

    // Try serving static root files from FRONTEND_DIST (e.g. /favicon.png, /robots.txt)
    if (req.method() == Method::GET || req.method() == Method::HEAD) && path != "/200.html" {
        let mut serve_dir =
            ServeDir::new(&state.config.frontend_dist).append_index_html_on_directories(false);
        if let Ok(resp) = serve_dir.try_call(req).await
            && (resp.status().is_success()
                || resp.status() == StatusCode::NOT_MODIFIED
                || resp.status() == StatusCode::PARTIAL_CONTENT)
        {
            return resp.into_response();
        }
    }

    serve_spa_shell(&state, StatusCode::NOT_FOUND).await
}

pub async fn serve_spa_shell(state: &AppState, status: StatusCode) -> Response {
    let shell_path = PathBuf::from(&state.config.frontend_dist).join("200.html");
    match tokio::fs::read_to_string(&shell_path).await {
        Ok(content) => (status, Html(content)).into_response(),
        Err(_) => {
            let resp_status = if status == StatusCode::NOT_FOUND {
                StatusCode::NOT_FOUND
            } else {
                StatusCode::SERVICE_UNAVAILABLE
            };
            (
                resp_status,
                "Frontend belum di-build: jalankan pnpm build di frontend/",
            )
                .into_response()
        }
    }
}
