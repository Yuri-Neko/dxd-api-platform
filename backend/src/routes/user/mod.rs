pub mod keys;
pub mod profile;

use crate::AppState;
use axum::Router;
use std::sync::Arc;

/// Category: `user` (authenticated user profile and personal API keys).
pub fn router() -> Router<Arc<AppState>> {
    Router::new().merge(profile::router()).merge(keys::router())
}
