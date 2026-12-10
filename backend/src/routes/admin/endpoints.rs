use crate::AppState;
use crate::auth::require_admin;
use crate::models::EndpointPayload;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::{get, put},
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route(
            "/api/admin/endpoints",
            get(admin_list_endpoints_handler).post(admin_create_endpoint_handler),
        )
        .route(
            "/api/admin/endpoints/{id}",
            put(admin_update_endpoint_handler).delete(admin_delete_endpoint_handler),
        )
}

async fn admin_list_endpoints_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Query(query): Query<SearchQuery>,
) -> impl IntoResponse {
    if let Err(resp) = require_admin(&state, &headers).await {
        return resp.into_response();
    }
    let eps = state.db.list_endpoints(query.q.as_deref()).await;
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": eps })),
    )
        .into_response()
}

async fn admin_create_endpoint_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(payload): Json<EndpointPayload>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.create_endpoint(&payload).await {
        Ok(ep) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Menambahkan endpoint {} {}", ep.method, ep.path),
                    "edit",
                )
                .await;
            (
                StatusCode::CREATED,
                Json(json!({ "success": true, "data": ep })),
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

async fn admin_update_endpoint_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(payload): Json<EndpointPayload>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.update_endpoint(id, &payload).await {
        Ok(()) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Admin memperbarui endpoint {}", payload.path),
                    "edit",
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

async fn admin_delete_endpoint_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    let admin = match require_admin(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.delete_endpoint(id).await {
        Ok(()) => {
            state
                .db
                .log_admin_activity(
                    &admin.username,
                    &format!("Menghapus endpoint #{id}"),
                    "edit",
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
