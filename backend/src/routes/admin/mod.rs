pub mod changelogs;
pub mod docs;
pub mod endpoints;
pub mod keys;
pub mod overview;
pub mod users;

use crate::AppState;
use axum::Router;
use std::sync::Arc;

/// Category: `admin` (all administrator-only management endpoints).
pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .merge(overview::router())
        .merge(users::router())
        .merge(endpoints::router())
        .merge(keys::router())
        .merge(docs::router())
        .merge(changelogs::router())
}
