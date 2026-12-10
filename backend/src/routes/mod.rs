pub mod admin;
pub mod auth;
pub mod docs;
pub mod downloader;
pub mod other;
pub mod pages;
pub mod user;

use crate::AppState;
use axum::Router;
use std::sync::Arc;

/// Combines all modular category routers into a single application router.
/// To add a new category or endpoint: create `src/routes/<category>/<endpoint>.rs`
/// and merge it here!
pub fn build_router() -> Router<Arc<AppState>> {
    Router::new()
        .merge(pages::router())
        .merge(other::router())
        .merge(auth::router())
        .merge(user::router())
        .merge(docs::router())
        .merge(downloader::router())
        .merge(admin::router())
}
