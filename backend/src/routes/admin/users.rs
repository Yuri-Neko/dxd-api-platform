use crate::AppState;
use crate::auth::require_admin;
use crate::models::{AdminCreateUserPayload, AdminUpdateUserPayload};
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, patch},
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct UserSearchQuery {
    pub q: Option<String>,
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/api/admin/users",
            get(admin_list_users_handler).post(admin_create_user_handler),
        )
        .route(
            "/api/admin/users/{id}",
            patch(admin_update_user_handler).delete(admin_delete_user_handler),
        )
}

async fn admin_list_users_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<UserSearchQuery>,
) -> impl IntoResponse {
    if let Err(resp) = require_admin(&state, &headers).await {
        return resp.into_response();
    }
    let users = state.db.list_users(query.q.as_deref()).await;
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": users })),
    )
        .into_response()
}

async fn admin_create_user_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(payload): Json<AdminCreateUserPayload>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    let role = if payload.role == "admin" {
        "admin"
    } else {
        "user"
    };
    match state
        .db
        .register_user(
            &payload.username,
            &payload.email,
            &payload.password,
            payload.display_name.as_deref(),
            role,
            true,
        )
        .await
    {
        Ok(user) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Menambahkan user baru: {}", user.username),
                    "user",
                )
                .await;
            (
                StatusCode::CREATED,
                Json(json!({ "success": true, "data": user })),
            )
                .into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}

async fn admin_update_user_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(payload): Json<AdminUpdateUserPayload>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    if admin.id == id {
        if let Some(ref role) = payload.role
            && role != "admin"
        {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "success": false,
                    "message": "Tidak bisa menurunkan role akun admin Anda sendiri."
                })),
            )
                .into_response();
        }
        if let Some(ref status) = payload.status
            && status != "active"
        {
            return (
                StatusCode::BAD_REQUEST,
                Json(json!({
                    "success": false,
                    "message": "Tidak bisa menonaktifkan akun admin Anda sendiri."
                })),
            )
                .into_response();
        }
    }
    match state
        .db
        .update_user(
            id,
            payload.role.as_deref(),
            payload.status.as_deref(),
            payload.display_name.as_deref(),
        )
        .await
    {
        Ok(()) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Memperbarui status/role user #{id}"),
                    "user",
                )
                .await;
            (StatusCode::OK, Json(json!({ "success": true }))).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}

async fn admin_delete_user_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    if admin.id == id {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "success": false,
                "message": "Tidak bisa menghapus akun admin yang sedang dipakai."
            })),
        )
            .into_response();
    }
    match state.db.delete_user(id).await {
        Ok(()) => {
            state
                .db
                .log_admin_activity(&admin.username, &format!("Menghapus user #{id}"), "user")
                .await;
            (StatusCode::OK, Json(json!({ "success": true }))).into_response()
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}
