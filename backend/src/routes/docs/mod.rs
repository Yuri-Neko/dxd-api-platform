pub mod changelogs;
pub mod overview;

use crate::AppState;
use axum::Router;
use std::sync::Arc;

/// Category: `docs` (documentation overview, endpoints catalog, public changelogs & RSS).
pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .merge(overview::router())
        .merge(changelogs::router())
}
