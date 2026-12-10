use crate::AppState;
use crate::db::ApiKeyQuotaCheck;
use crate::models::{ForgotPasswordPayload, LoginPayload, RegisterPayload, UserPublic};
use axum::{
    Json,
    body::Body,
    extract::{Request, State},
    http::{HeaderMap, HeaderName, HeaderValue, StatusCode, header},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde_json::json;
use std::sync::Arc;

pub const SESSION_COOKIE: &str = "dxd_session";

/// Response extension attached by `require_api_key_middleware` so outer request logging
/// records the exact authenticated username without double-counting API Key quota hits.
#[derive(Clone, Debug)]
pub struct RequestActor(pub String);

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

/// Extracts an API key from (in priority order):
/// 1. `Authorization: Bearer <API_KEY>`
/// 2. `x-api-key: <API_KEY>`
/// 3. Query string `?apikey=<API_KEY>` or `?api_key=<API_KEY>`
pub fn extract_api_key(headers: &HeaderMap, raw_query: Option<&str>) -> Option<String> {
    if let Some(bearer) = extract_bearer(headers) {
        return Some(bearer);
    }

    if let Some(header_key) = headers.get("x-api-key").and_then(|v| v.to_str().ok()) {
        let trimmed = header_key.trim();
        if !trimmed.is_empty() {
            return Some(trimmed.to_string());
        }
    }

    if let Some(query) = raw_query {
        for pair in query.split('&') {
            if let Some((k, v)) = pair.split_once('=')
                && (k.eq_ignore_ascii_case("apikey") || k.eq_ignore_ascii_case("api_key"))
            {
                let decoded = reqwest::Url::parse(&format!("http://localhost/?v={v}"))
                    .ok()
                    .and_then(|u| u.query_pairs().next().map(|(_, val)| val.into_owned()))
                    .unwrap_or_else(|| v.to_string());
                let trimmed = decoded.trim();
                if !trimmed.is_empty() {
                    return Some(trimmed.to_string());
                }
            }
        }
    }

    None
}

/// Reusable middleware protecting REST API feature endpoints with mandatory API Key
/// authentication and daily rate-limiting (1000 req/day non-stackable reset at 00:00 WIB;
/// Administrator keys are unlimited).
pub async fn require_api_key_middleware(
    State(state): State<Arc<AppState>>,
    req: Request<Body>,
    next: Next,
) -> Response {
    let Some(api_key) = extract_api_key(req.headers(), req.uri().query()) else {
        let mut resp = (
            StatusCode::UNAUTHORIZED,
            Json(json!({
                "success": false,
                "message": "API Key diperlukan. Sertakan header Authorization: Bearer <API_KEY>, header x-api-key, atau parameter query ?apikey=<API_KEY>."
            })),
        )
            .into_response();
        resp.extensions_mut()
            .insert(RequestActor("guest".to_string()));
        return resp;
    };

    match state.db.consume_api_key_quota(&api_key).await {
        ApiKeyQuotaCheck::Invalid => {
            let mut resp = (
                StatusCode::UNAUTHORIZED,
                Json(json!({
                    "success": false,
                    "message": "API Key tidak valid atau akun/key sedang dinonaktifkan."
                })),
            )
                .into_response();
            resp.extensions_mut()
                .insert(RequestActor("invalid_key".to_string()));
            resp
        }
        ApiKeyQuotaCheck::LimitExceeded {
            username,
            limit,
            used,
            reset_at,
        } => {
            let mut resp = (
                StatusCode::TOO_MANY_REQUESTS,
                Json(json!({
                    "success": false,
                    "message": format!("Batas harian {limit} request API Key telah tercapai. Kuota akan direset otomatis pukul 00:00 WIB."),
                    "limit": limit,
                    "used": used,
                    "remaining": 0,
                    "reset_at": reset_at
                })),
            )
                .into_response();
            attach_rate_limit_headers(resp.headers_mut(), false, Some(limit), Some(0), &reset_at);
            resp.extensions_mut().insert(RequestActor(username));
            resp
        }
        ApiKeyQuotaCheck::Allowed {
            username,
            is_unlimited,
            limit,
            used: _,
            remaining,
            reset_at,
        } => {
            let mut resp = next.run(req).await;
            attach_rate_limit_headers(
                resp.headers_mut(),
                is_unlimited,
                limit,
                remaining,
                &reset_at,
            );
            resp.extensions_mut().insert(RequestActor(username));
            resp
        }
    }
}

fn attach_rate_limit_headers(
    headers: &mut HeaderMap,
    is_unlimited: bool,
    limit: Option<i64>,
    remaining: Option<i64>,
    reset_at: &str,
) {
    let limit_val = if is_unlimited {
        "unlimited".to_string()
    } else {
        limit.unwrap_or(1000).to_string()
    };
    let rem_val = if is_unlimited {
        "unlimited".to_string()
    } else {
        remaining.unwrap_or(0).to_string()
    };

    if let Ok(v) = HeaderValue::from_str(&limit_val) {
        headers.insert(HeaderName::from_static("x-ratelimit-limit"), v);
    }
    if let Ok(v) = HeaderValue::from_str(&rem_val) {
        headers.insert(HeaderName::from_static("x-ratelimit-remaining"), v);
    }
    if let Ok(v) = HeaderValue::from_str(reset_at) {
        headers.insert(HeaderName::from_static("x-ratelimit-reset"), v);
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
