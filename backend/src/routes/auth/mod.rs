use crate::AppState;
use crate::auth::{
    auth_config_handler, forgot_password_handler, github_login_handler, login_handler,
    logout_handler, me_handler, register_handler,
};
use axum::{
    Router,
    routing::{get, post},
};
use std::sync::Arc;

/// Category: `auth` (session login/register, auth status, OAuth & password recovery).
pub fn router() -> Router<Arc<AppState>> {
    Router::new()
        .route("/api/auth/config", get(auth_config_handler))
        .route("/api/auth/register", post(register_handler))
        .route("/api/auth/login", post(login_handler))
        .route("/api/auth/logout", post(logout_handler))
        .route("/api/auth/me", get(me_handler))
        .route("/api/auth/github", get(github_login_handler))
        .route("/api/auth/forgot-password", post(forgot_password_handler))
}
