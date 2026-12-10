use crate::AppState;
use crate::tiktok::scrape_tiktok_v2;
use axum::{Json, Router, extract::Query, http::StatusCode, response::IntoResponse, routing::get};
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct TikTokQuery {
    pub url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TikTokBody {
    pub url: Option<String>,
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new().route(
        "/api/d/tiktok/v2",
        get(tiktok_v2_get_handler).post(tiktok_v2_post_handler),
    )
}

async fn tiktok_v2_get_handler(Query(query): Query<TikTokQuery>) -> impl IntoResponse {
    run_tiktok_v2(query.url).await
}

async fn tiktok_v2_post_handler(Json(body): Json<TikTokBody>) -> impl IntoResponse {
    run_tiktok_v2(body.url).await
}

async fn run_tiktok_v2(url_opt: Option<String>) -> impl IntoResponse {
    let Some(raw_url) = url_opt else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "status": false,
                "error": "URL parameter is required",
                "code": 400
            })),
        );
    };

    let url = raw_url.trim();
    if url.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "status": false,
                "error": "URL must be a non-empty string",
                "code": 400
            })),
        );
    }

    if url.len() > 1000 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "status": false,
                "error": "URL exceeds maximum length of 1000 characters",
                "code": 400
            })),
        );
    }

    match scrape_tiktok_v2(url).await {
        Ok(res) => (
            StatusCode::OK,
            Json(json!({
                "status": true,
                "data": res.data,
                "postId": res.post_id,
                "timestamp": Utc::now().to_rfc3339()
            })),
        ),
        Err(err) => {
            let status = if err.error == "invalid.url" {
                StatusCode::BAD_REQUEST
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };
            (
                status,
                Json(json!({
                    "status": false,
                    "error": err.message.unwrap_or(err.error),
                    "code": status.as_u16()
                })),
            )
        }
    }
}
