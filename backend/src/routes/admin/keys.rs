use crate::AppState;
use crate::auth::require_admin;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get, post},
};
use serde_json::json;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/admin/keys", get(admin_list_keys_handler))
        .route("/api/admin/keys/{id}/reset", post(admin_reset_key_handler))
        .route("/api/admin/keys/{id}", delete(admin_delete_key_handler))
}

async fn admin_list_keys_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(resp) = require_admin(&state, &headers).await {
        return resp.into_response();
    }
    let keys = state.db.list_all_keys().await;
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": keys })),
    )
        .into_response()
}

async fn admin_reset_key_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.reset_api_key(id).await {
        Ok(new_key) => {
            state
                .db
                .log_admin_activity(&admin.username, &format!("Reset API Key #{id}"), "key")
                .await;
            (
                StatusCode::OK,
                Json(json!({ "success": true, "key_value": new_key })),
            )
                .into_response()
        }
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}

async fn admin_delete_key_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.delete_api_key(id, None).await {
        Ok(()) => {
            state
                .db
                .log_admin_activity(&admin.username, &format!("Mencabut API Key #{id}"), "key")
                .await;
            (StatusCode::OK, Json(json!({ "success": true }))).into_response()
        }
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}
