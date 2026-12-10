use crate::AppState;
use crate::auth::require_admin;
use axum::{
    Json, Router,
    extract::{Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct LogQuery {
    pub q: Option<String>,
    pub limit: Option<i64>,
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/admin/overview", get(admin_overview_handler))
        .route("/api/admin/logs", get(admin_list_logs_handler))
        .route("/api/admin/settings", get(admin_settings_handler))
        .route("/api/admin/backup", get(admin_backup_handler))
}

async fn admin_overview_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(resp) = require_admin(&state, &headers).await {
        return resp.into_response();
    }
    let overview = state.db.get_admin_overview().await;
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": overview })),
    )
        .into_response()
}

async fn admin_list_logs_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<LogQuery>,
) -> impl IntoResponse {
    if let Err(resp) = require_admin(&state, &headers).await {
        return resp.into_response();
    }
    let limit = query.limit.unwrap_or(50).clamp(1, 200);
    let logs = state.db.list_request_logs(limit, query.q.as_deref()).await;
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": logs })),
    )
        .into_response()
}

async fn admin_settings_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(resp) = require_admin(&state, &headers).await {
        return resp.into_response();
    }
    (
        StatusCode::OK,
        Json(json!({
            "success": true,
            "data": {
                "service_name": state.config.service_name,
                "host": state.config.host,
                "port": state.config.port,
                "app_env": state.config.app_env,
                "cookie_secure": state.config.cookie_secure,
                "cors_allowed_origins": state.config.cors_allowed_origins,
                "database_path": state.config.database_path,
                "frontend_dist": state.config.frontend_dist,
                "otp_enabled": state.config.otp_enabled(),
                "smtp": {
                    "configured": state.config.smtp.is_configured(),
                    "host": state.config.smtp.host,
                    "port": state.config.smtp.port,
                    "from_email": state.config.smtp.from_email
                },
                "github_oauth": {
                    "configured": state.config.github.is_configured(),
                    "client_id_set": !state.config.github.client_id.is_empty(),
                    "redirect_uri": state.config.github.redirect_uri
                }
            }
        })),
    )
        .into_response()
}

async fn admin_backup_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    state
        .db
        .log_admin_activity(&admin.username, "Mengunduh backup database JSON", "doc")
        .await;
    let snapshot = state.db.export_backup_json().await;
    let body = serde_json::to_string_pretty(&snapshot).unwrap_or_else(|_| "{}".to_string());
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json; charset=utf-8"),
    );
    resp_headers.insert(
        header::CONTENT_DISPOSITION,
        HeaderValue::from_static("attachment; filename=\"dxd-api-backup.json\""),
    );
    (StatusCode::OK, resp_headers, body).into_response()
}
