use crate::AppState;
use crate::auth::require_admin;
use crate::models::DocArticlePayload;
use axum::{
    Json, Router,
    extract::{Path, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, put},
};
use serde_json::json;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/api/admin/docs",
            get(admin_list_docs_handler).post(admin_create_doc_handler),
        )
        .route(
            "/api/admin/docs/{id}",
            put(admin_update_doc_handler).delete(admin_delete_doc_handler),
        )
}

async fn admin_list_docs_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Err(resp) = require_admin(&state, &headers).await {
        return resp.into_response();
    }
    let docs = state.db.list_docs().await;
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": docs })),
    )
        .into_response()
}

async fn admin_create_doc_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(payload): Json<DocArticlePayload>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.create_doc(&payload).await {
        Ok(doc) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Menambahkan dokumentasi: {}", doc.title),
                    "doc",
                )
                .await;
            (
                StatusCode::CREATED,
                Json(json!({ "success": true, "data": doc })),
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

async fn admin_update_doc_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(payload): Json<DocArticlePayload>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.update_doc(id, &payload).await {
        Ok(()) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Memperbarui dokumentasi: {}", payload.title),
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

async fn admin_delete_doc_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.delete_doc(id).await {
        Ok(()) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Menghapus dokumentasi #{id}"),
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
