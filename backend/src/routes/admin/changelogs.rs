use crate::AppState;
use crate::auth::require_admin;
use crate::models::ChangelogPayload;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct AdminChangelogQuery {
    pub category: Option<String>,
    pub q: Option<String>,
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/api/admin/changelogs",
            get(admin_list_changelogs_handler).post(admin_create_changelog_handler),
        )
        .route(
            "/api/admin/changelogs/{id}",
            get(admin_get_changelog_handler)
                .put(admin_update_changelog_handler)
                .delete(admin_delete_changelog_handler),
        )
}

async fn admin_list_changelogs_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<AdminChangelogQuery>,
) -> impl IntoResponse {
    if let Err(resp) = require_admin(&state, &headers).await {
        return resp.into_response();
    }
    let items = state
        .db
        .list_changelogs(query.category.as_deref(), query.q.as_deref(), false)
        .await;
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": items })),
    )
        .into_response()
}

async fn admin_get_changelog_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    if let Err(resp) = require_admin(&state, &headers).await {
        return resp.into_response();
    }
    match state.db.get_changelog_by_id(id).await {
        Some(item) => (
            StatusCode::OK,
            Json(json!({ "success": true, "data": item })),
        )
            .into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "message": "Changelog tidak ditemukan." })),
        )
            .into_response(),
    }
}

async fn admin_create_changelog_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(payload): Json<ChangelogPayload>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.create_changelog(&admin.username, &payload).await {
        Ok(cl) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Mempublikasikan changelog {} — {}", cl.version, cl.title),
                    "doc",
                )
                .await;
            (
                StatusCode::CREATED,
                Json(json!({ "success": true, "data": cl })),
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

async fn admin_update_changelog_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(payload): Json<ChangelogPayload>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.update_changelog(id, &payload).await {
        Ok(()) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!(
                        "Memperbarui changelog {} — {}",
                        payload.version, payload.title
                    ),
                    "doc",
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

async fn admin_delete_changelog_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.delete_changelog(id).await {
        Ok(()) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Menghapus changelog #{id}"),
                    "doc",
                )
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
