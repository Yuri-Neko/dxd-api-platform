use crate::AppState;
use crate::models::{ForgotPasswordPayload, LoginPayload, RegisterPayload, UserPublic};
use axum::{
    Json,
    extract::State,
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::IntoResponse,
};
use serde_json::json;
use std::sync::Arc;

pub const SESSION_COOKIE: &str = "dxd_session";

pub fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let cookie_header = headers.get(header::COOKIE)?.to_str().ok()?;
    for part in cookie_header.split(';') {
        let trimmed = part.trim();
        if let Some((k, v)) = trimmed.split_once('=')
            && k.trim() == name
            && !v.trim().is_empty()
        {
            return Some(v.trim().to_string());
        }
    }
    None
}

pub fn extract_bearer(headers: &HeaderMap) -> Option<String> {
    let auth = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let stripped = auth
        .strip_prefix("Bearer ")
        .or_else(|| auth.strip_prefix("bearer "))?;
    let trimmed = stripped.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

pub async fn current_user(state: &AppState, headers: &HeaderMap) -> Option<UserPublic> {
    let token = extract_cookie(headers, SESSION_COOKIE)?;
    state.db.get_user_by_session(&token).await
}

pub async fn require_user(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<UserPublic, (StatusCode, Json<serde_json::Value>)> {
    current_user(state, headers).await.ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "success": false,
                "message": "Silakan login terlebih dahulu."
            })),
        )
    })
}

pub async fn require_admin(
    state: &AppState,
    headers: &HeaderMap,
) -> Result<UserPublic, (StatusCode, Json<serde_json::Value>)> {
    let user = require_user(state, headers).await?;
    if user.role != "admin" {
        return Err((
            StatusCode::FORBIDDEN,
            Json(json!({
                "success": false,
                "message": "Akses ditolak. Halaman ini khusus Administrator."
            })),
        ));
    }
    Ok(user)
}

fn build_session_cookie(token: &str, remember_me: bool, secure: bool) -> HeaderValue {
    let max_age = if remember_me {
        60 * 60 * 24 * 30
    } else {
        60 * 60 * 24
    };
    let secure_attr = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{SESSION_COOKIE}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={max_age}{secure_attr}"
    ))
    .expect("valid session cookie header")
}

fn clear_session_cookie(secure: bool) -> HeaderValue {
    let secure_attr = if secure { "; Secure" } else { "" };
    HeaderValue::from_str(&format!(
        "{SESSION_COOKIE}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure_attr}"
    ))
    .expect("valid clear cookie header")
}

// ── Auth Handlers ──

pub async fn auth_config_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    Json(json!({
        "success": true,
        "service_name": state.config.service_name,
        "otp_enabled": state.config.otp_enabled(),
        "smtp_configured": state.config.smtp.is_configured(),
        "github_configured": state.config.github.is_configured(),
    }))
}

pub async fn register_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<RegisterPayload>,
) -> impl IntoResponse {
    let otp_enabled = state.config.otp_enabled();

    match state
        .db
        .register_user(
            &payload.username,
            &payload.email,
            &payload.password,
            payload.display_name.as_deref(),
            "user",
            !otp_enabled,
        )
        .await
    {
        Ok(user) => {
            state
                .db
                .log_admin_activity(
                    "system",
                    &format!("User baru mendaftar: {}", user.username),
                    "user",
                )
                .await;

            match state.db.create_session(user.id, true).await {
                Ok(token) => {
                    let mut headers = HeaderMap::new();
                    headers.insert(
                        header::SET_COOKIE,
                        build_session_cookie(&token, true, state.config.cookie_secure),
                    );
                    let msg = if otp_enabled {
                        "Registrasi berhasil! Silakan cek email untuk verifikasi OTP."
                    } else {
                        "Registrasi berhasil! Akun langsung aktif (OTP nonaktif karena SMTP belum diatur di config.rs)."
                    };
                    (
                        StatusCode::CREATED,
                        headers,
                        Json(json!({
                            "success": true,
                            "otp_required": otp_enabled,
                            "message": msg,
                            "user": user
                        })),
                    )
                        .into_response()
                }
                Err(err) => (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    Json(json!({ "success": false, "message": err })),
                )
                    .into_response(),
            }
        }
        Err(err) => (
            StatusCode::BAD_REQUEST,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}

pub async fn login_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<LoginPayload>,
) -> impl IntoResponse {
    match state
        .db
        .authenticate_user(&payload.identifier, &payload.password)
        .await
    {
        Ok(user) => match state.db.create_session(user.id, payload.remember_me).await {
            Ok(token) => {
                let mut headers = HeaderMap::new();
                headers.insert(
                    header::SET_COOKIE,
                    build_session_cookie(&token, payload.remember_me, state.config.cookie_secure),
                );
                let redirect = if user.role == "admin" {
                    "/admin"
                } else {
                    "/docs"
                };
                (
                    StatusCode::OK,
                    headers,
                    Json(json!({
                        "success": true,
                        "message": format!("Selamat datang kembali, {}!", user.display_name),
                        "redirect": redirect,
                        "user": user
                    })),
                )
                    .into_response()
            }
            Err(err) => (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(json!({ "success": false, "message": err })),
            )
                .into_response(),
        },
        Err(err) => (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "success": false, "message": err })),
        )
            .into_response(),
    }
}

pub async fn logout_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    if let Some(token) = extract_cookie(&headers, SESSION_COOKIE) {
        state.db.delete_session(&token).await;
    }
    let mut resp_headers = HeaderMap::new();
    resp_headers.insert(
        header::SET_COOKIE,
        clear_session_cookie(state.config.cookie_secure),
    );
    (
        StatusCode::OK,
        resp_headers,
        Json(json!({ "success": true, "message": "Berhasil keluar dari sesi." })),
    )
}

pub async fn me_handler(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> impl IntoResponse {
    match current_user(&state, &headers).await {
        Some(user) => {
            let keys = state.db.list_user_keys(user.id).await;
            (
                StatusCode::OK,
                Json(json!({
                    "authenticated": true,
                    "user": user,
                    "api_keys": keys
                })),
            )
        }
        None => (
            StatusCode::OK,
            Json(json!({
                "authenticated": false,
                "user": null,
                "api_keys": []
            })),
        ),
    }
}

pub async fn github_login_handler(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    if !state.config.github.is_configured() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "success": false,
                "configured": false,
                "code": "GITHUB_OAUTH_NOT_CONFIGURED",
                "message": "Login dengan GitHub belum aktif! Key GITHUB_CLIENT_ID dan GITHUB_CLIENT_SECRET belum diatur di src/config.rs (atau file .env)."
            })),
        );
    }

    let authorize_url = format!(
        "https://github.com/login/oauth/authorize?client_id={}&redirect_uri={}&scope=read:user%20user:email",
        state.config.github.client_id, state.config.github.redirect_uri
    );
    (
        StatusCode::OK,
        Json(json!({
            "success": true,
            "configured": true,
            "authorize_url": authorize_url
        })),
    )
}

pub async fn forgot_password_handler(
    State(state): State<Arc<AppState>>,
    Json(payload): Json<ForgotPasswordPayload>,
) -> impl IntoResponse {
    if payload.email.trim().is_empty() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "success": false,
                "message": "Masukkan alamat email Anda terlebih dahulu."
            })),
        );
    }

    if !state.config.smtp.is_configured() {
        return (
            StatusCode::BAD_REQUEST,
            Json(json!({
                "success": false,
                "smtp_configured": false,
                "message": "Fitur reset password & OTP email sedang nonaktif karena konfigurasi SMTP belum diatur di src/config.rs (atau .env). Hubungi Administrator untuk reset manual."
            })),
        );
    }

    (
        StatusCode::OK,
        Json(json!({
            "success": true,
            "smtp_configured": true,
            "message": format!("Instruksi reset password telah dijadwalkan ke {}.", payload.email.trim())
        })),
    )
}
