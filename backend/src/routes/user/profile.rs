use crate::AppState;
use crate::auth::require_user;
use crate::models::UpdateProfilePayload;
use axum::{
    Json, Router,
    extract::State,
    http::{HeaderMap, StatusCode},
    response::IntoResponse,
    routing::get,
};
use serde_json::json;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route(
        "/api/profile",
        get(get_profile_handler).patch(update_profile_handler),
    )
}

async fn get_profile_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    let uptime_sec = state.started_at.elapsed().as_secs();
    let stats = state.db.get_user_profile_stats(user, uptime_sec).await;
    (
        StatusCode::OK,
        Json(json!({ "success": true, "data": stats })),
    )
        .into_response()
}

async fn update_profile_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(payload): Json<UpdateProfilePayload>,
) -> impl IntoResponse {
    let user = match require_user(&state, &headers).await {
        Ok(u) => u,
        Err(resp) => return resp.into_response(),
    };
    match state.db.update_user_profile(user.id, &payload).await {
        Ok(updated) => (
            StatusCode::OK,
            Json(json!({
                "success": true,
                "message": "Profil berhasil diperbarui.",
                "user": updated
            })),
        )
            .into_response(),
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}
