use crate::AppState;
use crate::tiktok::scrape_tiktok;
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
        "/api/downloader/tiktok",
        get(tiktok_get_handler).post(tiktok_post_handler),
    )
}

async fn tiktok_get_handler(Query(query): Query<TikTokQuery>) -> impl IntoResponse {
    run_tiktok(query.url).await
}

async fn tiktok_post_handler(Json(body): Json<TikTokBody>) -> impl IntoResponse {
    run_tiktok(body.url).await
}

async fn run_tiktok(url_opt: Option<String>) -> impl IntoResponse {
    let Some(raw_url) = url_opt else {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "success": false,
                "message": "Parameter url wajib diisi."
            })),
        );
    };

    let url = raw_url.trim();
    if url.is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "success": false,
                "message": "URL tidak boleh kosong."
            })),
        );
    }

    if url.len() > 1000 {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "success": false,
                "message": "URL melebihi batas maksimal 1000 karakter."
            })),
        );
    }

    match scrape_tiktok(url).await {
        Ok(res) => (
            StatusCode::OK,
            Json(json!({
                "success": true,
                "post_id": res.post_id,
                "data": res.data,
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
                    "success": false,
                    "message": err.message.unwrap_or(err.error)
                })),
            )
        }
    }
}
