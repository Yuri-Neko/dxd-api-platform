pub mod admin;
pub mod auth;
pub mod docs;
pub mod downloader;
pub mod other;
pub mod pages;
pub mod user;

use crate::AppState;
use axum::{Router, middleware};
use std::sync::Arc;

/// Combines all modular category routers into a single application router.
/// Feature routers (such as `downloader`) are protected by mandatory API Key
/// authentication with daily 1000-request quota (reset 00:00 WIB; Admin unlimited).
pub fn build_router(state: Arc<AppState>) -> Router<Arc<AppState>> {
    let protected_downloader = downloader::router().route_layer(middleware::from_fn_with_state(
        state,
        crate::auth::require_api_key_middleware,
    ));

    Router::new()
        .merge(pages::router())
        .merge(other::router())
        .merge(auth::router())
        .merge(user::router())
        .merge(docs::router())
        .merge(protected_downloader)
        .merge(admin::router())
}
