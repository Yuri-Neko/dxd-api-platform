pub mod health;

use crate::AppState;
use axum::Router;
use std::sync::Arc;

/// Category: `other` (health, stats, utilities).
/// Add new endpoints in `src/routes/other/<name>.rs` and merge below.
pub fn router() -> Router<Arc<AppState>> {
    Router::new().merge(health::router())
}
