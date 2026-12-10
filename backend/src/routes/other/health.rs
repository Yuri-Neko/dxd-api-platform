use crate::AppState;
use crate::system::collect_stats;
use axum::{Json, Router, extract::State, response::IntoResponse, routing::get};
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/health", get(stats_handler))
        .route("/api/stats", get(stats_handler))
}

pub async fn stats_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let service = state.config.service_name.clone();
    let runner = state.config.runner_name.clone();
    let process_uptime = state.started_at.elapsed().as_secs();

    let stats = tokio::task::spawn_blocking(move || {
        collect_stats(&service, runner.as_deref(), process_uptime)
    })
    .await
    .expect("Failed to collect system stats");

    Json(stats)
}
