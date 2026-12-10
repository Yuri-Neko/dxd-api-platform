use api_rust_stats::{
    AppState, build_app,
    config::{AppConfig, GithubOAuthConfig, SmtpConfig},
    db::{Database, hash_password},
};
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
};
use http_body_util::BodyExt;
use rand::Rng;
use serde_json::{Value, json};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;
use tower::ServiceExt;

struct TempTestDir {
    path: PathBuf,
}

impl TempTestDir {
    fn new(prefix: &str) -> Self {
        let suffix: u64 = rand::thread_rng().r#gen();
        let path = std::env::temp_dir().join(format!("dxd_api_{prefix}_{suffix:016x}"));
        std::fs::create_dir_all(&path).expect("create temp dir");
        Self { path }
    }

    fn db_path(&self) -> String {
        self.path.join("test.db").to_string_lossy().to_string()
    }

    fn dist_dir(&self) -> PathBuf {
        self.path.join("dist")
    }

    fn write_spa_shell(&self, html: &str) {
        let dist = self.dist_dir();
        std::fs::create_dir_all(&dist).expect("create dist dir");
        std::fs::write(dist.join("200.html"), html).expect("write 200.html");
    }
}

impl Drop for TempTestDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn test_config(db_path: String, frontend_dist: String, cookie_secure: bool) -> AppConfig {
    AppConfig {
        host: "127.0.0.1".to_string(),
        port: 19133,
        app_env: if cookie_secure {
            "production".to_string()
        } else {
            "development".to_string()
        },
        cookie_secure,
        cors_allowed_origins: vec![
            "http://localhost:5173".to_string(),
            "http://127.0.0.1:5173".to_string(),
        ],
        service_name: "highschool-dxd-api".to_string(),
        runner_name: Some("Test-Runner".to_string()),
        database_path: db_path,
        frontend_dist,
        default_admin_username: "admin".to_string(),
        default_admin_email: "admin@dxd.docs".to_string(),
        default_admin_password: "admin123".to_string(),
        smtp: SmtpConfig {
            host: String::new(),
            port: 587,
            username: String::new(),
            password: String::new(),
            from_email: String::new(),
        },
        github: GithubOAuthConfig {
            client_id: String::new(),
            client_secret: String::new(),
            redirect_uri: "http://localhost:19133/api/auth/github/callback".to_string(),
        },
    }
}

async fn setup_app(dir: &TempTestDir, cookie_secure: bool) -> (Router, Arc<AppState>) {
    let config = test_config(
        dir.db_path(),
        dir.dist_dir().to_string_lossy().to_string(),
        cookie_secure,
    );
    let db = Database::open(&config).await.expect("open test db");
    let state = Arc::new(AppState {
        config,
        db,
        started_at: Instant::now(),
    });
    let app = build_app(state.clone());
    (app, state)
}

async fn send_json(
    app: &Router,
    method: Method,
    uri: &str,
    cookie: Option<&str>,
    body: Option<Value>,
) -> (StatusCode, axum::http::HeaderMap, Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        builder = builder.header(header::COOKIE, c);
    }
    let req = if let Some(json_body) = body {
        builder
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json_body.to_string()))
            .unwrap()
    } else {
        builder.body(Body::empty()).unwrap()
    };

    let resp = app.clone().oneshot(req).await.expect("router oneshot");
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = resp
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes();
    let parsed: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
    (status, headers, parsed)
}

async fn send_raw(
    app: &Router,
    method: Method,
    uri: &str,
    cookie: Option<&str>,
) -> (StatusCode, axum::http::HeaderMap, String) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(c) = cookie {
        builder = builder.header(header::COOKIE, c);
    }
    let req = builder.body(Body::empty()).unwrap();
    let resp = app.clone().oneshot(req).await.expect("router oneshot");
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = resp
        .into_body()
        .collect()
        .await
        .expect("collect body")
        .to_bytes();
    let text = String::from_utf8_lossy(&bytes).to_string();
    (status, headers, text)
}

fn extract_session_cookie(headers: &axum::http::HeaderMap) -> Option<String> {
    let raw = headers.get(header::SET_COOKIE)?.to_str().ok()?;
    let pair = raw.split(';').next()?.trim();
    if pair.starts_with("dxd_session=") {
        Some(pair.to_string())
    } else {
        None
    }
}

async fn login_cookie(app: &Router, identifier: &str, password: &str) -> (String, String) {
    let (status, headers, _) = send_json(
        app,
        Method::POST,
        "/api/auth/login",
        None,
        Some(json!({
            "identifier": identifier,
            "password": password,
            "remember_me": true
        })),
    )
    .await;
    assert_eq!(
        status,
        StatusCode::OK,
        "login should succeed for {identifier}"
    );
    let full_header = headers
        .get(header::SET_COOKIE)
        .expect("Set-Cookie header")
        .to_str()
        .unwrap()
        .to_string();
    let pair = extract_session_cookie(&headers).expect("dxd_session cookie");
    (pair, full_header)
}

#[tokio::test]
async fn stats_and_health_exact_schema() {
    let dir = TempTestDir::new("stats");
    let (app, _) = setup_app(&dir, false).await;

    for endpoint in ["/api/stats", "/health"] {
        let (status, _, body) = send_json(&app, Method::GET, endpoint, None, None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], true);
        assert_eq!(body["service"], "highschool-dxd-api");
        assert!(body["time"].as_str().is_some_and(|s| s.ends_with('Z')));

        let dev = &body["device"];
        assert!(dev["hostname"].is_string());
        assert!(dev["platform"].is_string());
        assert!(dev["arch"].is_string());
        assert!(dev["uptime"].is_string());
        assert!(dev["uptime_sec"].is_u64());
        assert!(dev["rust"].as_str().is_some_and(|s| s.starts_with('v')));
        assert_eq!(dev["runner"], "Test-Runner");

        assert!(dev["cpu"]["model"].is_string());
        assert!(dev["cpu"]["cores"].as_u64().unwrap_or(0) >= 1);
        assert!(dev["cpu"]["speed_mhz"].is_u64());
        assert_eq!(dev["cpu"]["load_avg"].as_array().map(Vec::len), Some(3));
        assert!(dev["cpu"]["load_avg_readable"].is_string());

        assert!(dev["memory"]["total"].is_string());
        assert!(dev["memory"]["used"].is_string());
        assert!(dev["memory"]["available"].is_string());
        assert!(dev["memory"]["total_bytes"].as_u64().unwrap_or(0) > 0);
        assert!(dev["memory"]["used_bytes"].is_u64());

        assert!(dev["swap"]["total"].is_string());
        assert!(dev["swap"]["used"].is_string());
        assert!(dev["swap"]["total_bytes"].is_u64());

        assert!(dev["disk"]["total"].is_string());
        assert!(dev["disk"]["free"].is_string());
        assert!(dev["disk"]["used"].is_string());
        assert!(dev["disk"]["total_bytes"].is_u64());
        assert!(dev["disk"]["free_bytes"].is_u64());

        assert!(dev["process"]["pid"].as_u64().unwrap_or(0) > 0);
        assert!(dev["process"]["rss"].is_string());
        assert!(dev["process"]["uptime"].is_string());
        assert!(dev["process"]["rss_bytes"].is_u64());
    }
}

#[tokio::test]
async fn auth_lifecycle_and_cookie_security() {
    let dir = TempTestDir::new("auth");
    let (app, _) = setup_app(&dir, true).await;

    // Register a new user
    let (status, reg_headers, reg_body) = send_json(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({
            "username": "issei",
            "email": "issei@dxd.local",
            "password": "boostedpassword",
            "display_name": "Issei Hyoudou"
        })),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(reg_body["success"], true);
    assert_eq!(reg_body["user"]["username"], "issei");
    assert_eq!(reg_body["user"]["role"], "user");

    let reg_set_cookie = reg_headers
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(reg_set_cookie.contains("HttpOnly"));
    assert!(reg_set_cookie.contains("SameSite=Lax"));
    assert!(reg_set_cookie.contains("Path=/"));
    assert!(reg_set_cookie.contains("; Secure"));

    // Invalid credentials must fail with 401
    let (bad_status, _, bad_body) = send_json(
        &app,
        Method::POST,
        "/api/auth/login",
        None,
        Some(json!({
            "identifier": "issei",
            "password": "wrongpassword"
        })),
    )
    .await;
    assert_eq!(bad_status, StatusCode::UNAUTHORIZED);
    assert_eq!(bad_body["success"], false);

    // Valid login via email
    let (cookie, login_set_cookie) = login_cookie(&app, "issei@dxd.local", "boostedpassword").await;
    assert!(login_set_cookie.contains("; Secure"));

    // /api/auth/me authenticated
    let (me_status, _, me_body) =
        send_json(&app, Method::GET, "/api/auth/me", Some(&cookie), None).await;
    assert_eq!(me_status, StatusCode::OK);
    assert_eq!(me_body["authenticated"], true);
    assert_eq!(me_body["user"]["username"], "issei");
    assert!(
        me_body["api_keys"]
            .as_array()
            .is_some_and(|a| !a.is_empty())
    );

    // Logout clears session
    let (lo_status, lo_headers, lo_body) =
        send_json(&app, Method::POST, "/api/auth/logout", Some(&cookie), None).await;
    assert_eq!(lo_status, StatusCode::OK);
    assert_eq!(lo_body["success"], true);
    let clear_cookie = lo_headers
        .get(header::SET_COOKIE)
        .unwrap()
        .to_str()
        .unwrap();
    assert!(clear_cookie.contains("Max-Age=0"));
    assert!(clear_cookie.contains("; Secure"));

    // Session cookie no longer works after logout
    let (me2_status, _, me2_body) =
        send_json(&app, Method::GET, "/api/auth/me", Some(&cookie), None).await;
    assert_eq!(me2_status, StatusCode::OK);
    assert_eq!(me2_body["authenticated"], false);
    assert!(me2_body["user"].is_null());
}

#[tokio::test]
async fn rbac_guest_user_admin_enforcement() {
    let dir = TempTestDir::new("rbac");
    let (app, _) = setup_app(&dir, false).await;

    // Register normal user
    let (reg_status, reg_headers, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({
            "username": "kiba",
            "email": "kiba@dxd.local",
            "password": "swordpassword",
            "display_name": "Yuuto Kiba"
        })),
    )
    .await;
    assert_eq!(reg_status, StatusCode::CREATED);
    let user_cookie = extract_session_cookie(&reg_headers).unwrap();

    // Admin login
    let (admin_cookie, _) = login_cookie(&app, "admin", "admin123").await;

    // Guest gets 401 on protected endpoints
    for uri in [
        "/api/profile",
        "/api/keys",
        "/api/admin/overview",
        "/api/admin/users",
    ] {
        let (st, _, body) = send_json(&app, Method::GET, uri, None, None).await;
        assert_eq!(st, StatusCode::UNAUTHORIZED, "guest {uri} should be 401");
        assert_eq!(body["success"], false);
    }

    // Normal user gets 200 on /api/profile & /api/keys, 403 on /api/admin/*
    let (st, _, prof_body) =
        send_json(&app, Method::GET, "/api/profile", Some(&user_cookie), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(prof_body["success"], true);
    assert_eq!(prof_body["data"]["user"]["username"], "kiba");

    for uri in [
        "/api/admin/overview",
        "/api/admin/users",
        "/api/admin/endpoints",
        "/api/admin/changelogs",
        "/api/admin/settings",
    ] {
        let (st, _, body) = send_json(&app, Method::GET, uri, Some(&user_cookie), None).await;
        assert_eq!(st, StatusCode::FORBIDDEN, "user {uri} should be 403");
        assert_eq!(body["success"], false);
    }

    // Admin gets 200 on /api/admin/*
    for uri in [
        "/api/admin/overview",
        "/api/admin/users",
        "/api/admin/endpoints",
        "/api/admin/changelogs",
        "/api/admin/settings",
    ] {
        let (st, _, body) = send_json(&app, Method::GET, uri, Some(&admin_cookie), None).await;
        assert_eq!(st, StatusCode::OK, "admin {uri} should be 200");
        assert_eq!(body["success"], true);
    }

    // Admin user search ?q=
    let (st, _, search_body) = send_json(
        &app,
        Method::GET,
        "/api/admin/users?q=kiba",
        Some(&admin_cookie),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let found = search_body["data"].as_array().unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found[0]["username"], "kiba");
}

#[tokio::test]
async fn server_side_page_guards_and_fallbacks() {
    let dir = TempTestDir::new("pages");
    let (app, _) = setup_app(&dir, false).await;

    // Before frontend build (no 200.html), valid public page returns 503
    let (st, _, text) = send_raw(&app, Method::GET, "/", None).await;
    assert_eq!(st, StatusCode::SERVICE_UNAVAILABLE);
    assert!(text.contains("Frontend belum di-build"));

    // Write simulated SvelteKit 200.html SPA shell
    dir.write_spa_shell("<!doctype html><html><body>DXD_SPA_SHELL</body></html>");

    // Register normal user & login admin
    let (_, reg_headers, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({
            "username": "asia",
            "email": "asia@dxd.local",
            "password": "healerpassword"
        })),
    )
    .await;
    let user_cookie = extract_session_cookie(&reg_headers).unwrap();
    let (admin_cookie, _) = login_cookie(&app, "admin", "admin123").await;

    // Guest accessing public & guest routes -> 200 SPA shell
    for path in [
        "/",
        "/endpoints",
        "/endpoints/1",
        "/changelogs",
        "/changelogs/v1.0.0",
        "/login",
        "/register",
    ] {
        let (st, _, body) = send_raw(&app, Method::GET, path, None).await;
        assert_eq!(st, StatusCode::OK, "guest {path} should be 200");
        assert!(body.contains("DXD_SPA_SHELL"));
    }

    // Guest accessing protected user/admin routes -> 303 /login?next=<path>
    for path in [
        "/docs",
        "/profile",
        "/playground",
        "/admin",
        "/admin/users",
        "/admin/backup",
    ] {
        let (st, headers, _) = send_raw(&app, Method::GET, path, None).await;
        assert_eq!(st, StatusCode::SEE_OTHER, "guest {path} should be 303");
        assert_eq!(
            headers.get(header::LOCATION).unwrap().to_str().unwrap(),
            format!("/login?next={path}")
        );
    }

    // Logged-in normal user: /docs & /profile & /playground -> 200, /login -> 303 /docs, /admin/* -> 303 /docs?error=admin_only
    for path in ["/docs", "/profile", "/playground"] {
        let (st, _, body) = send_raw(&app, Method::GET, path, Some(&user_cookie)).await;
        assert_eq!(st, StatusCode::OK);
        assert!(body.contains("DXD_SPA_SHELL"));
    }
    for path in ["/login", "/register"] {
        let (st, headers, _) = send_raw(&app, Method::GET, path, Some(&user_cookie)).await;
        assert_eq!(st, StatusCode::SEE_OTHER);
        assert_eq!(
            headers.get(header::LOCATION).unwrap().to_str().unwrap(),
            "/docs"
        );
    }
    for path in [
        "/admin",
        "/admin/users",
        "/admin/endpoints",
        "/admin/keys",
        "/admin/changelogs",
        "/admin/docs",
        "/admin/logs",
        "/admin/settings",
        "/admin/monitoring",
        "/admin/backup",
    ] {
        let (st, headers, _) = send_raw(&app, Method::GET, path, Some(&user_cookie)).await;
        assert_eq!(st, StatusCode::SEE_OTHER, "user {path} should be 303");
        assert_eq!(
            headers.get(header::LOCATION).unwrap().to_str().unwrap(),
            "/docs?error=admin_only"
        );
    }

    // Admin can access all /admin/* routes -> 200
    for path in [
        "/admin",
        "/admin/users",
        "/admin/monitoring",
        "/admin/backup",
    ] {
        let (st, _, body) = send_raw(&app, Method::GET, path, Some(&admin_cookie)).await;
        assert_eq!(st, StatusCode::OK, "admin {path} should be 200");
        assert!(body.contains("DXD_SPA_SHELL"));
    }

    // Unmatched /api/* returns 404 JSON
    let (st, _, api_404) = send_json(&app, Method::GET, "/api/does-not-exist", None, None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(api_404["success"], false);
    assert_eq!(api_404["message"], "Endpoint tidak ditemukan");

    // Unmatched non-API returns 404 with 200.html SPA body
    let (st, _, spa_404) = send_raw(&app, Method::GET, "/totally-unknown-page", None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert!(spa_404.contains("DXD_SPA_SHELL"));

    // /assets alias serves existing images from frontend/static/images fallback
    let (st, headers, _) = send_raw(&app, Method::GET, "/assets/avatar-rias.png", None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(
        headers
            .get(header::CONTENT_TYPE)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("image/png")
    );
}

#[tokio::test]
async fn admin_crud_changelogs_endpoints_and_self_protection() {
    let dir = TempTestDir::new("admin_crud");
    let (app, _) = setup_app(&dir, false).await;
    let (admin_cookie, _) = login_cookie(&app, "admin", "admin123").await;

    // 1. Admin cannot self-delete, self-demote, or self-suspend
    let (_, _, me_body) =
        send_json(&app, Method::GET, "/api/auth/me", Some(&admin_cookie), None).await;
    let admin_id = me_body["user"]["id"].as_i64().unwrap();

    let (st, _, body) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/admin/users/{admin_id}"),
        Some(&admin_cookie),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["success"], false);

    let (st, _, body) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/admin/users/{admin_id}"),
        Some(&admin_cookie),
        Some(json!({ "role": "user" })),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["success"], false);

    let (st, _, body) = send_json(
        &app,
        Method::PATCH,
        &format!("/api/admin/users/{admin_id}"),
        Some(&admin_cookie),
        Some(json!({ "status": "suspended" })),
    )
    .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["success"], false);

    // 2. Changelogs CRUD + draft visibility
    let (st, _, draft_res) = send_json(
        &app,
        Method::POST,
        "/api/admin/changelogs",
        Some(&admin_cookie),
        Some(json!({
            "version": "v2.0.0-draft",
            "title": "Rilis Draft Internal",
            "category": "Fitur Baru",
            "release_date": "2026-12-10",
            "summary": "Belum dipublikasikan",
            "content_markdown": "- Fitur uji coba",
            "status": "draft"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let draft_id = draft_res["data"]["id"].as_i64().unwrap();
    assert_eq!(draft_res["data"]["status"], "draft");

    // Public list, detail by id, detail by version, and RSS must NOT return draft
    let (_, _, pub_list) = send_json(&app, Method::GET, "/api/changelogs", None, None).await;
    assert!(
        pub_list["data"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["version"] != "v2.0.0-draft")
    );
    let (st, _, _) = send_json(
        &app,
        Method::GET,
        &format!("/api/changelogs/{draft_id}"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _, _) = send_json(
        &app,
        Method::GET,
        "/api/changelogs/v2.0.0-draft",
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let (st, _, rss_xml) = send_raw(&app, Method::GET, "/api/changelogs/rss", None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(!rss_xml.contains("v2.0.0-draft"));

    // Admin list & admin detail MUST return draft
    let (st, _, admin_cl) = send_json(
        &app,
        Method::GET,
        &format!("/api/admin/changelogs/{draft_id}"),
        Some(&admin_cookie),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(admin_cl["data"]["status"], "draft");

    // Publish the draft via PUT
    let (st, _, _) = send_json(
        &app,
        Method::PUT,
        &format!("/api/admin/changelogs/{draft_id}"),
        Some(&admin_cookie),
        Some(json!({
            "version": "v2.0.0",
            "title": "Rilis Resmi 2.0",
            "category": "Rilis Utama",
            "release_date": "2026-12-10",
            "summary": "Resmi dipublikasikan",
            "content_markdown": "- Migrasi SQLx selesai",
            "status": "published"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    // Now visible publicly by ID and by version slug, and in RSS
    let (st, _, by_ver) = send_json(&app, Method::GET, "/api/changelogs/v2.0.0", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(by_ver["data"]["id"], draft_id);
    assert_eq!(by_ver["data"]["status"], "published");

    let (_, _, rss_xml_after) = send_raw(&app, Method::GET, "/api/changelogs/rss", None).await;
    assert!(rss_xml_after.contains("v2.0.0"));

    // Delete changelog
    let (st, _, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/admin/changelogs/{draft_id}"),
        Some(&admin_cookie),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _, _) = send_json(&app, Method::GET, "/api/changelogs/v2.0.0", None, None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);

    // 3. Endpoints CRUD with request_params, request_headers, request_body
    let (st, _, ep_created) = send_json(
        &app,
        Method::POST,
        "/api/admin/endpoints",
        Some(&admin_cookie),
        Some(json!({
            "method": "POST",
            "path": "/api/custom/test/{id}",
            "category": "Custom",
            "summary": "Custom Test Endpoint",
            "description": "Endpoint untuk uji CRUD",
            "auth_required": true,
            "status": "active",
            "sample_response": "{\"success\":true}",
            "request_params": [
                { "name": "id", "in": "path", "type": "integer", "required": true, "description": "Resource ID" }
            ],
            "request_headers": [
                { "name": "Authorization", "in": "header", "type": "string", "required": true, "description": "Bearer token" }
            ],
            "request_body": "{\"name\":\"demo\"}"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let ep_id = ep_created["data"]["id"].as_i64().unwrap();
    assert!(ep_created["data"]["request_params"].is_array());
    assert!(ep_created["data"]["request_headers"].is_array());

    // Fetch via public detail endpoint GET /api/docs/endpoints/{id}
    let (st, _, ep_detail) = send_json(
        &app,
        Method::GET,
        &format!("/api/docs/endpoints/{ep_id}"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(ep_detail["data"]["request_params"][0]["name"], "id");
    assert_eq!(ep_detail["data"]["request_params"][0]["in"], "path");
    assert_eq!(
        ep_detail["data"]["request_headers"][0]["name"],
        "Authorization"
    );
    assert_eq!(ep_detail["data"]["request_body"], "{\"name\":\"demo\"}");

    // Update endpoint status to deprecated
    let (st, _, _) = send_json(
        &app,
        Method::PUT,
        &format!("/api/admin/endpoints/{ep_id}"),
        Some(&admin_cookie),
        Some(json!({
            "method": "POST",
            "path": "/api/custom/test/{id}",
            "category": "Custom",
            "summary": "Custom Test Endpoint Updated",
            "description": "Updated desc",
            "auth_required": true,
            "status": "deprecated",
            "sample_response": "{\"success\":true}",
            "request_params": [],
            "request_headers": [],
            "request_body": ""
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (_, _, ep_after) = send_json(
        &app,
        Method::GET,
        &format!("/api/docs/endpoints/{ep_id}"),
        None,
        None,
    )
    .await;
    assert_eq!(ep_after["data"]["status"], "deprecated");

    // Backup includes changelogs with status & endpoints with request_params
    let (st, _, backup_body) = send_json(
        &app,
        Method::GET,
        "/api/admin/backup",
        Some(&admin_cookie),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert!(backup_body["changelogs"][0]["status"].is_string());
    assert!(backup_body["endpoints"][0]["request_params"].is_array());

    // Delete endpoint
    let (st, _, _) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/admin/endpoints/{ep_id}"),
        Some(&admin_cookie),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _, _) = send_json(
        &app,
        Method::GET,
        &format!("/api/docs/endpoints/{ep_id}"),
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn legacy_db_migration_is_idempotent_and_preserves_data() {
    let dir = TempTestDir::new("legacy_migration");
    let db_path = dir.db_path();

    // Create a legacy DB matching the OLD rusqlite schema (no changelogs table, endpoints without doc columns)
    {
        let opts = SqliteConnectOptions::new()
            .filename(&db_path)
            .create_if_missing(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opts)
            .await
            .expect("create legacy db");

        sqlx::query(
            "CREATE TABLE users (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                username TEXT NOT NULL UNIQUE,
                display_name TEXT NOT NULL,
                email TEXT NOT NULL UNIQUE,
                password_hash TEXT NOT NULL,
                role TEXT NOT NULL DEFAULT 'user',
                status TEXT NOT NULL DEFAULT 'active',
                otp_verified INTEGER NOT NULL DEFAULT 1,
                avatar_url TEXT NOT NULL DEFAULT '/assets/avatar-user.png',
                created_at TEXT NOT NULL,
                last_login TEXT
            )",
        )
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "CREATE TABLE endpoints (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                method TEXT NOT NULL,
                path TEXT NOT NULL,
                category TEXT NOT NULL,
                summary TEXT NOT NULL,
                description TEXT NOT NULL,
                auth_required INTEGER NOT NULL DEFAULT 0,
                status TEXT NOT NULL DEFAULT 'active',
                sample_response TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
        )
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "CREATE TABLE request_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                method TEXT NOT NULL,
                endpoint TEXT NOT NULL,
                username TEXT NOT NULL,
                status_code INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL,
                bytes_sent INTEGER NOT NULL DEFAULT 0
            )",
        )
        .execute(&pool)
        .await
        .unwrap();

        let pw = hash_password("legacysecret").unwrap();
        sqlx::query(
            "INSERT INTO users (username, display_name, email, password_hash, role, status, otp_verified, avatar_url, created_at)
             VALUES ('legacyadmin', 'Legacy Admin', 'legacy@dxd.docs', ?1, 'admin', 'active', 1, '/assets/avatar-rias.png', '2026-01-01T00:00:00Z')",
        )
        .bind(&pw)
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO endpoints (method, path, category, summary, description, auth_required, status, sample_response, updated_at)
             VALUES ('POST', '/api/auth/login', 'Authentication', 'Legacy Login Summary', 'Legacy desc', 0, 'active', '{}', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO endpoints (method, path, category, summary, description, auth_required, status, sample_response, updated_at)
             VALUES ('GET', '/api/legacy/custom', 'Custom', 'Custom Legacy Route', 'Must survive', 0, 'active', '{}', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .unwrap();

        sqlx::query(
            "INSERT INTO request_logs (timestamp, method, endpoint, username, status_code, duration_ms, bytes_sent)
             VALUES ('2026-01-01T00:00:00Z', 'GET', '/api/stats', 'legacyadmin', 200, 5, 512)",
        )
        .execute(&pool)
        .await
        .unwrap();

        pool.close().await;
    }

    let config = test_config(
        db_path.clone(),
        dir.dist_dir().to_string_lossy().to_string(),
        false,
    );

    // First migration run
    let db1 = Database::open(&config).await.expect("first open");
    let users1 = db1.list_users(None).await;
    assert_eq!(
        users1.len(),
        1,
        "existing admin exists so no extra admin seeded"
    );
    assert_eq!(users1[0].username, "legacyadmin");

    let eps1 = db1.list_endpoints(None).await;
    let legacy_login = eps1
        .iter()
        .find(|e| e.method == "POST" && e.path == "/api/auth/login")
        .expect("legacy login endpoint survived");
    assert_eq!(legacy_login.summary, "Legacy Login Summary");
    assert!(
        !legacy_login.request_body.is_empty(),
        "empty request_body should be backfilled"
    );
    assert!(
        !legacy_login.request_headers.is_empty(),
        "empty request_headers should be backfilled"
    );

    assert!(
        eps1.iter().any(|e| e.path == "/api/legacy/custom"),
        "custom legacy endpoint survived"
    );
    assert!(
        eps1.iter()
            .any(|e| e.method == "GET" && e.path == "/api/profile"),
        "missing real endpoint GET /api/profile inserted"
    );
    assert!(
        eps1.iter()
            .any(|e| e.method == "GET" && e.path == "/api/docs/endpoints/{id}"),
        "missing real endpoint GET /api/docs/endpoints/{{id}} inserted"
    );
    assert!(
        eps1.iter()
            .any(|e| e.method == "GET" && e.path == "/api/changelogs/{id}"),
        "missing real endpoint GET /api/changelogs/{{id}} inserted"
    );

    let cls1 = db1.list_changelogs(None, None, true).await;
    assert_eq!(cls1.len(), 1, "single v1.0.0 changelog seeded");
    assert_eq!(cls1[0].status, "published");

    let logs1 = db1.list_request_logs(50, None).await;
    assert_eq!(logs1.len(), 1, "legacy request_log survived");

    // Customize POST /api/auth/login request_body to verify backfill won't overwrite non-empty data
    sqlx::query("UPDATE endpoints SET request_body = '{\"custom\":true}' WHERE id = ?1")
        .bind(legacy_login.id)
        .execute(db1.pool())
        .await
        .unwrap();

    let ep_count_after_first = eps1.len();
    drop(db1);

    // Second migration run (idempotency check)
    let db2 = Database::open(&config).await.expect("second open");
    assert_eq!(db2.list_users(None).await.len(), 1);
    assert_eq!(db2.list_endpoints(None).await.len(), ep_count_after_first);
    assert_eq!(db2.list_changelogs(None, None, false).await.len(), 1);
    assert_eq!(db2.list_request_logs(50, None).await.len(), 1);

    let login_after_second = db2.get_endpoint_by_id(legacy_login.id).await.unwrap();
    assert_eq!(
        login_after_second.request_body, "{\"custom\":true}",
        "custom non-empty request_body must not be overwritten"
    );
}

#[tokio::test]
async fn cors_allows_configured_origin_and_blocks_unknown_origin() {
    let dir = TempTestDir::new("cors");
    let (app, _) = setup_app(&dir, false).await;

    let allowed_req = Request::builder()
        .method(Method::GET)
        .uri("/health")
        .header(header::ORIGIN, "http://localhost:5173")
        .body(Body::empty())
        .unwrap();
    let allowed_resp = app.clone().oneshot(allowed_req).await.unwrap();
    assert_eq!(
        allowed_resp
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .unwrap(),
        "http://localhost:5173"
    );
    assert_eq!(
        allowed_resp
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_CREDENTIALS)
            .unwrap(),
        "true"
    );

    let denied_req = Request::builder()
        .method(Method::GET)
        .uri("/health")
        .header(header::ORIGIN, "https://evil.example.com")
        .body(Body::empty())
        .unwrap();
    let denied_resp = app.clone().oneshot(denied_req).await.unwrap();
    assert!(
        denied_resp
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none()
    );
}

#[tokio::test]
async fn user_profile_api_keys_and_request_logging() {
    let dir = TempTestDir::new("user_keys_logs");
    let (app, state) = setup_app(&dir, false).await;

    // Register user
    let (st, reg_headers, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({
            "username": "akeno",
            "email": "akeno@dxd.local",
            "password": "lightningpassword",
            "display_name": "Akeno Himejima"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let user_cookie = extract_session_cookie(&reg_headers).unwrap();

    // Create a new API key
    let (st, _, key_created) = send_json(
        &app,
        Method::POST,
        "/api/keys",
        Some(&user_cookie),
        Some(json!({ "name": "CI Key" })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let key_id = key_created["data"]["id"].as_i64().unwrap();
    let key_val = key_created["data"]["key_value"]
        .as_str()
        .unwrap()
        .to_string();
    assert!(key_val.starts_with("dxd_live_"));

    // Call /api/stats with Bearer API key -> logs exact byte count and increments key usage
    let bearer_req = Request::builder()
        .method(Method::GET)
        .uri("/api/stats")
        .header(header::AUTHORIZATION, format!("Bearer {key_val}"))
        .body(Body::empty())
        .unwrap();
    let bearer_resp = app.clone().oneshot(bearer_req).await.unwrap();
    assert_eq!(bearer_resp.status(), StatusCode::OK);

    // Verify request_logs recorded non-zero bytes_sent under username "akeno"
    let logs = state.db.list_request_logs(20, Some("akeno")).await;
    let stats_log = logs
        .iter()
        .find(|l| l.endpoint == "/api/stats")
        .expect("stats request should be logged");
    assert!(stats_log.bytes_sent > 100);
    assert_eq!(stats_log.status_code, 200);

    // Update profile
    let (st, _, upd) = send_json(
        &app,
        Method::PATCH,
        "/api/profile",
        Some(&user_cookie),
        Some(json!({
            "display_name": "Queen Akeno",
            "avatar_url": "/images/avatar-rias.png"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(upd["user"]["display_name"], "Queen Akeno");
    assert_eq!(upd["user"]["avatar_url"], "/images/avatar-rias.png");

    // Delete personal key
    let (st, _, del_res) = send_json(
        &app,
        Method::DELETE,
        &format!("/api/keys/{key_id}"),
        Some(&user_cookie),
        None,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(del_res["success"], true);

    // Public changelog detail works by numeric id as well as version string
    let (st, _, cl_by_id) = send_json(&app, Method::GET, "/api/changelogs/1", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(cl_by_id["data"]["id"], 1);
    assert_eq!(cl_by_id["data"]["status"], "published");
}

#[tokio::test]
async fn api_key_auth_daily_quota_reset_and_admin_unlimited() {
    let dir = TempTestDir::new("api_key_quota");
    let (app, state) = setup_app(&dir, false).await;

    // 1. Missing API key on /api/downloader/tiktok -> 401
    let (st, _, body) = send_json(&app, Method::GET, "/api/downloader/tiktok", None, None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    assert_eq!(body["success"], false);

    // 2. Invalid API key -> 401
    let (st, _, body) = send_json(
        &app,
        Method::GET,
        "/api/downloader/tiktok?apikey=dxd_live_invalid_key",
        None,
        None,
    )
    .await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);
    assert_eq!(body["success"], false);

    // 3. Public /api/stats still works WITHOUT API key
    let (st, _, stats_body) = send_json(&app, Method::GET, "/api/stats", None, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(stats_body["status"], true);

    // 4. Register regular user -> gets default API key (non-admin -> 1000/day limit)
    let (st, reg_headers, _) = send_json(
        &app,
        Method::POST,
        "/api/auth/register",
        None,
        Some(json!({
            "username": "kiba",
            "email": "kiba@dxd.local",
            "password": "swordpassword",
            "display_name": "Yuuto Kiba"
        })),
    )
    .await;
    assert_eq!(st, StatusCode::CREATED);
    let user_cookie = extract_session_cookie(&reg_headers).unwrap();

    let (st, _, keys_json) =
        send_json(&app, Method::GET, "/api/keys", Some(&user_cookie), None).await;
    assert_eq!(st, StatusCode::OK);
    let user_key_id = keys_json["data"][0]["id"].as_i64().unwrap();
    let user_key = keys_json["data"][0]["key_value"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(keys_json["data"][0]["daily_limit"], 1000);
    assert_eq!(keys_json["data"][0]["daily_remaining"], 1000);
    assert_eq!(keys_json["data"][0]["is_unlimited"], false);

    // 5. All 3 auth transports work and consume EXACTLY 1 hit each (reaching 400 missing URL after auth passes)
    // 5a. Authorization: Bearer <key>
    let req1 = Request::builder()
        .method(Method::GET)
        .uri("/api/downloader/tiktok")
        .header(header::AUTHORIZATION, format!("Bearer {user_key}"))
        .body(Body::empty())
        .unwrap();
    let resp1 = app.clone().oneshot(req1).await.unwrap();
    assert_eq!(resp1.status(), StatusCode::BAD_REQUEST);
    assert_eq!(resp1.headers().get("x-ratelimit-limit").unwrap(), "1000");
    assert_eq!(resp1.headers().get("x-ratelimit-remaining").unwrap(), "999");

    // 5b. x-api-key header
    let req2 = Request::builder()
        .method(Method::POST)
        .uri("/api/downloader/tiktok")
        .header("x-api-key", &user_key)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"url":""}"#))
        .unwrap();
    let resp2 = app.clone().oneshot(req2).await.unwrap();
    assert_eq!(resp2.status(), StatusCode::BAD_REQUEST);
    assert_eq!(resp2.headers().get("x-ratelimit-remaining").unwrap(), "998");

    // 5c. Query ?apikey=<key>
    let req3 = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/downloader/tiktok?apikey={user_key}"))
        .body(Body::empty())
        .unwrap();
    let resp3 = app.clone().oneshot(req3).await.unwrap();
    assert_eq!(resp3.status(), StatusCode::BAD_REQUEST);
    assert_eq!(resp3.headers().get("x-ratelimit-remaining").unwrap(), "997");

    // Verify zero double-counting: total requests_count == 3 and daily_requests_count == 3
    let (st, _, keys_after_3) =
        send_json(&app, Method::GET, "/api/keys", Some(&user_cookie), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(keys_after_3["data"][0]["requests_count"], 3);
    assert_eq!(keys_after_3["data"][0]["daily_requests_count"], 3);
    assert_eq!(keys_after_3["data"][0]["daily_remaining"], 997);

    // 6. Hard cap at 1000/day: set daily_requests_count = 999 for today -> 1000th passes, 1001st returns 429
    let (today_wib, _) = api_rust_stats::db::current_quota_day_wib();
    sqlx::query(
        "UPDATE api_keys SET daily_requests_count = 999, daily_reset_date = ?1 WHERE id = ?2",
    )
    .bind(&today_wib)
    .bind(user_key_id)
    .execute(state.db.pool())
    .await
    .unwrap();

    let req_1000 = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/downloader/tiktok?apikey={user_key}"))
        .body(Body::empty())
        .unwrap();
    let resp_1000 = app.clone().oneshot(req_1000).await.unwrap();
    assert_eq!(resp_1000.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        resp_1000.headers().get("x-ratelimit-remaining").unwrap(),
        "0"
    );

    let req_1001 = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/downloader/tiktok?apikey={user_key}"))
        .body(Body::empty())
        .unwrap();
    let resp_1001 = app.clone().oneshot(req_1001).await.unwrap();
    assert_eq!(resp_1001.status(), StatusCode::TOO_MANY_REQUESTS);
    assert_eq!(
        resp_1001.headers().get("x-ratelimit-remaining").unwrap(),
        "0"
    );
    let body_429_bytes = resp_1001
        .into_body()
        .collect()
        .await
        .expect("collect 429 body")
        .to_bytes();
    let body_429: Value = serde_json::from_slice(&body_429_bytes).unwrap();
    assert_eq!(body_429["success"], false);
    assert_eq!(body_429["limit"], 1000);
    assert_eq!(body_429["used"], 1000);
    assert_eq!(body_429["remaining"], 0);

    // 7. Daily reset at 00:00 WIB (non-stackable!): simulate yesterday with 400 used -> today resets to 0/1000 (NEVER 1600!)
    sqlx::query(
        "UPDATE api_keys SET daily_requests_count = 400, daily_reset_date = '2020-01-01' WHERE id = ?1",
    )
    .bind(user_key_id)
    .execute(state.db.pool())
    .await
    .unwrap();

    let (st, _, keys_new_day) =
        send_json(&app, Method::GET, "/api/keys", Some(&user_cookie), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(keys_new_day["data"][0]["daily_requests_count"], 0);
    assert_eq!(keys_new_day["data"][0]["daily_remaining"], 1000);

    let req_after_reset = Request::builder()
        .method(Method::GET)
        .uri(format!("/api/downloader/tiktok?apikey={user_key}"))
        .body(Body::empty())
        .unwrap();
    let resp_after_reset = app.clone().oneshot(req_after_reset).await.unwrap();
    assert_eq!(resp_after_reset.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        resp_after_reset
            .headers()
            .get("x-ratelimit-remaining")
            .unwrap(),
        "999"
    );

    // 8. Admin key is UNLIMITED even when daily_requests_count > 5000
    let (admin_cookie, _) = login_cookie(&app, "admin", "admin123").await;
    let (st, _, adm_keys) =
        send_json(&app, Method::GET, "/api/keys", Some(&admin_cookie), None).await;
    assert_eq!(st, StatusCode::OK);
    let admin_key_id = adm_keys["data"][0]["id"].as_i64().unwrap();
    let admin_key = adm_keys["data"][0]["key_value"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(adm_keys["data"][0]["is_unlimited"], true);
    assert!(adm_keys["data"][0]["daily_limit"].is_null());

    sqlx::query(
        "UPDATE api_keys SET daily_requests_count = 5000, daily_reset_date = ?1 WHERE id = ?2",
    )
    .bind(&today_wib)
    .bind(admin_key_id)
    .execute(state.db.pool())
    .await
    .unwrap();

    let req_admin = Request::builder()
        .method(Method::GET)
        .uri("/api/downloader/tiktok")
        .header("x-api-key", &admin_key)
        .body(Body::empty())
        .unwrap();
    let resp_admin = app.clone().oneshot(req_admin).await.unwrap();
    assert_eq!(resp_admin.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        resp_admin.headers().get("x-ratelimit-limit").unwrap(),
        "unlimited"
    );
    assert_eq!(
        resp_admin.headers().get("x-ratelimit-remaining").unwrap(),
        "unlimited"
    );

    // 9. Douyin endpoint enforces the same API Key guard and URL validation
    let (st, _, _) = send_json(&app, Method::GET, "/api/downloader/douyin", None, None).await;
    assert_eq!(st, StatusCode::UNAUTHORIZED);

    let req_douyin_invalid = Request::builder()
        .method(Method::POST)
        .uri("/api/downloader/douyin")
        .header("x-api-key", &admin_key)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from(r#"{"url":"https://example.com/not-douyin"}"#))
        .unwrap();
    let resp_douyin_invalid = app.clone().oneshot(req_douyin_invalid).await.unwrap();
    assert_eq!(resp_douyin_invalid.status(), StatusCode::BAD_REQUEST);
    assert_eq!(
        resp_douyin_invalid
            .headers()
            .get("x-ratelimit-limit")
            .unwrap(),
        "unlimited"
    );
}
