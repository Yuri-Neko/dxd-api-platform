pub mod douyin;
pub mod tiktok;

use crate::AppState;
use axum::Router;
use std::sync::Arc;

pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .merge(douyin::router())
        .merge(tiktok::router())
}
