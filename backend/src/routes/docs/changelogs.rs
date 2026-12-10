use crate::AppState;
use axum::{
    Json, Router,
    extract::{Path, Query, State},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::IntoResponse,
    routing::get,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

#[derive(Debug, Deserialize)]
pub struct ChangelogQuery {
    pub category: Option<String>,
    pub q: Option<String>,
}

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/changelogs", get(list_changelogs_handler))
        .route("/api/changelogs/rss", get(changelogs_rss_handler))
        .route("/api/changelogs/{slug}", get(get_changelog_handler))
}

async fn list_changelogs_handler(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ChangelogQuery>,
) -> impl IntoResponse {
    let items = state
        .db
        .list_changelogs(query.category.as_deref(), query.q.as_deref(), true)
        .await;
    Json(json!({ "success": true, "data": items }))
}

async fn get_changelog_handler(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> impl IntoResponse {
    match state.db.get_changelog_by_slug(&slug, true).await {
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

async fn changelogs_rss_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let items = state.db.list_changelogs(None, None, true).await;
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\">\n<channel>\n<title>High School DxD Web API — Changelog</title>\n<description>Catatan rilis dan pembaruan resmi High School DxD Web API</description>\n",
    );
    for c in items {
        let esc = |s: &str| {
            s.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
        };
        xml.push_str(&format!(
            "<item><title>{} — {}</title><category>{}</category><pubDate>{}</pubDate><description>{}</description></item>\n",
            esc(&c.version),
            esc(&c.title),
            esc(&c.category),
            esc(&c.release_date),
            esc(&c.summary)
        ));
    }
    xml.push_str("</channel>\n</rss>\n");

    let mut headers = HeaderMap::new();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/rss+xml; charset=utf-8"),
    );
    (StatusCode::OK, headers, xml)
}
