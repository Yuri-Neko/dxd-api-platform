use crate::AppState;
use crate::auth::require_user;
use crate::models::CreateApiKeyPayload;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{delete, get},
};
use serde_json::json;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/api/keys",
            get(list_my_keys_handler).post(create_my_key_handler),
        )
        .route("/api/keys/{id}", delete(delete_my_key_handler))
}

async fn list_my_keys_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    let keys = state.db.list_user_keys(user.id).await;
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": keys })),
    )
        .into_response()
}

async fn create_my_key_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(payload): Json<CreateApiKeyPayload>,
) -> impl IntoResponse {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.create_api_key(user.id, &payload.name).await {
        Ok(key) => (
            StatusCode::CREATED,
            Json(json!({ "success": true, "data": key })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}

async fn delete_my_key_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.delete_api_key(id, Some(user.id)).await {
        Ok(()) => (
            StatusCode::OK,
            Json(json!({ "success": true, "message": "API Key dihapus." })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}
