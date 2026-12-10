use crate::AppState;
use crate::system::format_uptime_id;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    routing::get,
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
        .route("/api/docs/overview", get(docs_overview_handler))
        .route("/api/docs/endpoints", get(docs_endpoints_handler))
        .route(
            "/api/docs/endpoints/{id}",
            get(docs_endpoint_detail_handler),
        )
}

async fn docs_overview_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let endpoints = state.db.list_endpoints(None).await;
    let docs = state.db.list_docs().await;
    let users = state.db.list_users(None).await;
    let changelogs = state.db.list_changelogs(None, None, true).await;
    let process_uptime_sec = state.started_at.elapsed().as_secs();

    Json(json!({
        "success": true,
        "version": format!("v{}", env!("CARGO_PKG_VERSION")),
        "service": state.config.service_name,
        "uptime_sec": process_uptime_sec,
        "uptime_human": format_uptime_id(process_uptime_sec),
        "endpoints_count": endpoints.len(),
        "developers_count": users.len(),
        "endpoints": endpoints,
        "docs": docs,
        "changelogs": changelogs
    }))
}

async fn docs_endpoints_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<SearchQuery>,
) -> impl IntoResponse {
    let endpoints = state.db.list_endpoints(query.q.as_deref()).await;
    Json(json!({ "success": true, "data": endpoints }))
}

async fn docs_endpoint_detail_handler(
    State(state): State<Arc<AppState>>,
    Path(id): Path<i64>,
) -> impl IntoResponse {
    match state.db.get_endpoint_by_id(id).await {
        Some(endpoint) => (
            StatusCode::OK,
            Json(json!({ "success": true, "data": endpoint })),
        )
            .into_response(),
        None => (
            StatusCode::NOT_FOUND,
            Json(json!({ "success": false, "message": "Endpoint tidak ditemukan." })),
        )
            .into_response(),
    }
}
