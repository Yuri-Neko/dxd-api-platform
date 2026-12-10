use crate::config::AppConfig;
use crate::models::{
    AdminActivityRecord, AdminOverview, ApiKeyRecord, ChangelogPayload, ChangelogRecord,
    DailyRequestPoint, DocArticlePayload, DocArticleRecord, EndpointParamDoc, EndpointPayload,
    EndpointRecord, ProfileStatsResponse, RequestLogRecord, StatusBreakdown, UpdateProfilePayload,
    UserPublic,
};
use crate::system::{collect_hardware_usage, format_bytes_short, format_uptime_id};
use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use chrono::{Duration, FixedOffset, Utc};
use rand::Rng;
use serde_json::{Value, json};
use sqlx::{
    Row,
    sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions, SqliteRow},
};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::Duration as StdDuration;

/// Fixed daily request cap per API Key for non-admin users.
/// Non-stackable: resets cleanly to 0 every day at 00:00 WIB (UTC+7).
pub const DAILY_API_KEY_LIMIT: i64 = 1000;

/// Returns `(today_ymd_wib, next_midnight_wib_rfc3339)`.
pub fn current_quota_day_wib() -> (String, String) {
    let wib = FixedOffset::east_opt(7 * 3600).expect("valid WIB offset");
    let now_wib = Utc::now().with_timezone(&wib);
    let today = now_wib.format("%Y-%m-%d").to_string();
    let tomorrow = (now_wib.date_naive() + Duration::days(1))
        .format("%Y-%m-%d")
        .to_string();
    let next_reset = format!("{tomorrow}T00:00:00+07:00");
    (today, next_reset)
}

#[derive(Debug, Clone)]
pub enum ApiKeyQuotaCheck {
    Invalid,
    LimitExceeded {
        username: String,
        limit: i64,
        used: i64,
        reset_at: String,
    },
    Allowed {
        username: String,
        is_unlimited: bool,
        limit: Option<i64>,
        used: i64,
        remaining: Option<i64>,
        reset_at: String,
    },
}

#[derive(Clone)]
pub struct Database {
    pool: SqlitePool,
}

struct SeedEndpoint {
    method: &'static str,
    path: &'static str,
    category: &'static str,
    summary: &'static str,
    description: &'static str,
    auth_required: bool,
    sample_response: &'static str,
    request_params: &'static str,
    request_headers: &'static str,
    request_body: &'static str,
}

impl Database {
    pub async fn open(config: &AppConfig) -> Result<Self, String> {
        if let Some(parent) = Path::new(&config.database_path).parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("Gagal membuat direktori database: {e}"))?;
        }

        let options = SqliteConnectOptions::new()
            .filename(&config.database_path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal)
            .foreign_keys(true)
            .busy_timeout(StdDuration::from_secs(5));

        let pool = SqlitePoolOptions::new()
            .max_connections(5)
            .connect_with(options)
            .await
            .map_err(|e| format!("Gagal membuka SQLite: {e}"))?;

        let db = Self { pool };
        db.migrate().await?;
        db.initialize_defaults(config).await?;
        Ok(db)
    }

    pub fn pool(&self) -> &SqlitePool {
        &self.pool
    }

    async fn migrate(&self) -> Result<(), String> {
        let statements = [
            "CREATE TABLE IF NOT EXISTS users (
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
            "CREATE TABLE IF NOT EXISTS sessions (
                token TEXT PRIMARY KEY,
                user_id INTEGER NOT NULL,
                remember_me INTEGER NOT NULL DEFAULT 0,
                expires_at TEXT NOT NULL,
                created_at TEXT NOT NULL,
                FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            "CREATE TABLE IF NOT EXISTS api_keys (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                user_id INTEGER NOT NULL,
                name TEXT NOT NULL,
                key_value TEXT NOT NULL UNIQUE,
                status TEXT NOT NULL DEFAULT 'active',
                requests_count INTEGER NOT NULL DEFAULT 0,
                created_at TEXT NOT NULL,
                last_used_at TEXT,
                FOREIGN KEY(user_id) REFERENCES users(id) ON DELETE CASCADE
            )",
            "CREATE TABLE IF NOT EXISTS endpoints (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                method TEXT NOT NULL,
                path TEXT NOT NULL,
                category TEXT NOT NULL,
                summary TEXT NOT NULL,
                description TEXT NOT NULL,
                auth_required INTEGER NOT NULL DEFAULT 0,
                status TEXT NOT NULL DEFAULT 'active',
                sample_response TEXT NOT NULL,
                request_params TEXT NOT NULL DEFAULT '[]',
                request_headers TEXT NOT NULL DEFAULT '[]',
                request_body TEXT NOT NULL DEFAULT '',
                updated_at TEXT NOT NULL
            )",
            "CREATE TABLE IF NOT EXISTS request_logs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                timestamp TEXT NOT NULL,
                method TEXT NOT NULL,
                endpoint TEXT NOT NULL,
                username TEXT NOT NULL,
                status_code INTEGER NOT NULL,
                duration_ms INTEGER NOT NULL,
                bytes_sent INTEGER NOT NULL DEFAULT 0
            )",
            "CREATE TABLE IF NOT EXISTS admin_activities (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                actor TEXT NOT NULL,
                action TEXT NOT NULL,
                icon_type TEXT NOT NULL DEFAULT 'edit',
                created_at TEXT NOT NULL
            )",
            "CREATE TABLE IF NOT EXISTS docs_articles (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                slug TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                category TEXT NOT NULL,
                content TEXT NOT NULL,
                version TEXT NOT NULL DEFAULT 'v1.0.0',
                updated_at TEXT NOT NULL
            )",
            "CREATE TABLE IF NOT EXISTS changelogs (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                version TEXT NOT NULL,
                title TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Rilis Utama',
                release_date TEXT NOT NULL,
                summary TEXT NOT NULL DEFAULT '',
                content_markdown TEXT NOT NULL DEFAULT '',
                cover_image TEXT NOT NULL DEFAULT '/assets/cover-rias.png',
                status TEXT NOT NULL DEFAULT 'published',
                created_by TEXT NOT NULL DEFAULT 'admin',
                created_at TEXT NOT NULL,
                updated_at TEXT NOT NULL
            )",
        ];

        for sql in statements {
            sqlx::query(sql)
                .execute(&self.pool)
                .await
                .map_err(|e| format!("Gagal migrasi SQLite: {e}"))?;
        }

        // Idempotent column additions on existing `endpoints` table
        let endpoint_cols = self.table_columns("endpoints").await?;
        if !endpoint_cols.contains("request_params") {
            sqlx::query(
                "ALTER TABLE endpoints ADD COLUMN request_params TEXT NOT NULL DEFAULT '[]'",
            )
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Gagal menambah kolom endpoints.request_params: {e}"))?;
        }
        if !endpoint_cols.contains("request_headers") {
            sqlx::query(
                "ALTER TABLE endpoints ADD COLUMN request_headers TEXT NOT NULL DEFAULT '[]'",
            )
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Gagal menambah kolom endpoints.request_headers: {e}"))?;
        }
        if !endpoint_cols.contains("request_body") {
            sqlx::query("ALTER TABLE endpoints ADD COLUMN request_body TEXT NOT NULL DEFAULT ''")
                .execute(&self.pool)
                .await
                .map_err(|e| format!("Gagal menambah kolom endpoints.request_body: {e}"))?;
        }

        // Idempotent column additions on existing `changelogs` table
        let changelog_cols = self.table_columns("changelogs").await?;
        if !changelog_cols.contains("status") {
            sqlx::query(
                "ALTER TABLE changelogs ADD COLUMN status TEXT NOT NULL DEFAULT 'published'",
            )
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Gagal menambah kolom changelogs.status: {e}"))?;
        }

        // Idempotent column additions on existing `api_keys` table for daily 1000-req quota (reset 00:00 WIB)
        let key_cols = self.table_columns("api_keys").await?;
        if !key_cols.contains("daily_requests_count") {
            sqlx::query(
                "ALTER TABLE api_keys ADD COLUMN daily_requests_count INTEGER NOT NULL DEFAULT 0",
            )
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Gagal menambah kolom api_keys.daily_requests_count: {e}"))?;
        }
        if !key_cols.contains("daily_reset_date") {
            sqlx::query(
                "ALTER TABLE api_keys ADD COLUMN daily_reset_date TEXT NOT NULL DEFAULT ''",
            )
            .execute(&self.pool)
            .await
            .map_err(|e| format!("Gagal menambah kolom api_keys.daily_reset_date: {e}"))?;
        }

        Ok(())
    }

    async fn table_columns(&self, table: &str) -> Result<HashSet<String>, String> {
        let query = format!("PRAGMA table_info({table})");
        let rows = sqlx::query(&query)
            .fetch_all(&self.pool)
            .await
            .map_err(|e| format!("Gagal membaca PRAGMA table_info({table}): {e}"))?;

        let mut cols = HashSet::with_capacity(rows.len());
        for row in rows {
            if let Ok(name) = row.try_get::<String, _>("name") {
                cols.insert(name);
            }
        }
        Ok(cols)
    }

    /// Initializes ONLY real required records (default admin from config when no admin exists,
    /// real active API routes catalog with true handler contracts, real docs guides, and
    /// initial v1.0.0 changelog when empty). Zero dummy users, zero fake logs, zero fake metrics.
    async fn initialize_defaults(&self, config: &AppConfig) -> Result<(), String> {
        let now_str = Utc::now().to_rfc3339();

        // 1. Ensure the configured Administrator account exists ONLY if no admin exists yet
        let admin_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE role = 'admin'")
                .fetch_one(&self.pool)
                .await
                .unwrap_or(0);

        if admin_count == 0 {
            let clash: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM users WHERE lower(username) = lower(?1) OR lower(email) = lower(?2)",
            )
            .bind(&config.default_admin_username)
            .bind(&config.default_admin_email)
            .fetch_one(&self.pool)
            .await
            .unwrap_or(0);

            if clash == 0 {
                let admin_hash = hash_password_async(config.default_admin_password.clone()).await?;
                let admin_key = generate_api_key();

                let res = sqlx::query(
                    "INSERT INTO users (username, display_name, email, password_hash, role, status, otp_verified, avatar_url, created_at)
                     VALUES (?1, ?2, ?3, ?4, 'admin', 'active', 1, '/assets/avatar-rias.png', ?5)",
                )
                .bind(&config.default_admin_username)
                .bind("Administrator")
                .bind(&config.default_admin_email)
                .bind(&admin_hash)
                .bind(&now_str)
                .execute(&self.pool)
                .await
                .map_err(|e| format!("Gagal membuat akun admin default: {e}"))?;

                let admin_id = res.last_insert_rowid();
                let _ = sqlx::query(
                    "INSERT INTO api_keys (user_id, name, key_value, status, requests_count, created_at)
                     VALUES (?1, 'Admin Default Key', ?2, 'active', 0, ?3)",
                )
                .bind(admin_id)
                .bind(&admin_key)
                .bind(&now_str)
                .execute(&self.pool)
                .await;

                let _ = sqlx::query(
                    "INSERT INTO admin_activities (actor, action, icon_type, created_at)
                     VALUES ('system', 'Inisialisasi database SQLite & akun Administrator default', 'doc', ?1)",
                )
                .bind(&now_str)
                .execute(&self.pool)
                .await;
            }
        }

        // 2. Insert-if-missing real active endpoints + backfill empty doc contract fields
        for ep in canonical_endpoints() {
            let existing = sqlx::query(
                "SELECT id, request_params, request_headers, request_body
                 FROM endpoints
                 WHERE UPPER(method) = ?1 AND path = ?2
                 LIMIT 1",
            )
            .bind(ep.method)
            .bind(ep.path)
            .fetch_optional(&self.pool)
            .await
            .map_err(|e| format!("Gagal memeriksa katalog endpoint: {e}"))?;

            if let Some(row) = existing {
                let id: i64 = row.try_get("id").unwrap_or_default();
                let cur_params: String = row.try_get("request_params").unwrap_or_default();
                let cur_headers: String = row.try_get("request_headers").unwrap_or_default();
                let cur_body: String = row.try_get("request_body").unwrap_or_default();

                let mut next_params = cur_params.clone();
                let mut next_headers = cur_headers.clone();
                let mut next_body = cur_body.clone();
                let mut changed = false;

                if is_default_json_array(&cur_params) && !is_default_json_array(ep.request_params) {
                    next_params = ep.request_params.to_string();
                    changed = true;
                }
                if is_default_json_array(&cur_headers) && !is_default_json_array(ep.request_headers)
                {
                    next_headers = ep.request_headers.to_string();
                    changed = true;
                }
                if cur_body.trim().is_empty() && !ep.request_body.trim().is_empty() {
                    next_body = ep.request_body.to_string();
                    changed = true;
                }

                if changed {
                    let _ = sqlx::query(
                        "UPDATE endpoints
                         SET request_params = ?1, request_headers = ?2, request_body = ?3
                         WHERE id = ?4",
                    )
                    .bind(&next_params)
                    .bind(&next_headers)
                    .bind(&next_body)
                    .bind(id)
                    .execute(&self.pool)
                    .await;
                }
            } else {
                let _ = sqlx::query(
                    "INSERT INTO endpoints
                     (method, path, category, summary, description, auth_required, status, sample_response, request_params, request_headers, request_body, updated_at)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'active', ?7, ?8, ?9, ?10, ?11)",
                )
                .bind(ep.method)
                .bind(ep.path)
                .bind(ep.category)
                .bind(ep.summary)
                .bind(ep.description)
                .bind(i64::from(ep.auth_required))
                .bind(ep.sample_response)
                .bind(ep.request_params)
                .bind(ep.request_headers)
                .bind(ep.request_body)
                .bind(&now_str)
                .execute(&self.pool)
                .await;
            }
        }

        // 3. Initial real documentation guides (only if table is empty)
        let docs_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM docs_articles")
            .fetch_one(&self.pool)
            .await
            .unwrap_or(0);
        if docs_count == 0 {
            let articles = [
                (
                    "health-stats",
                    "Endpoint Health & Spesifikasi Server (/api/stats)",
                    "Health & Stats",
                    "Panggil `GET /api/stats` atau `GET /health` untuk memperoleh status server real-time lengkap: hostname, platform kernel, arsitektur CPU, load average, RAM, swap, disk root, uptime bahasa Indonesia, versi Rust, serta PID/RSS proses.",
                ),
                (
                    "autentikasi",
                    "Autentikasi User, API Key & Konfigurasi OTP/GitHub",
                    "Autentikasi",
                    "Registrasi akun baru melalui `/register` (atau `/login`) langsung aktif tanpa OTP selama SMTP belum diatur di `src/config.rs` / `.env`. Login dengan GitHub akan otomatis menampilkan alert jika `GITHUB_CLIENT_ID` dan `GITHUB_CLIENT_SECRET` belum dikonfigurasi.",
                ),
            ];
            for (slug, title, cat, content) in articles {
                let _ = sqlx::query(
                    "INSERT INTO docs_articles (slug, title, category, content, version, updated_at)
                     VALUES (?1, ?2, ?3, ?4, 'v1.0.0', ?5)",
                )
                .bind(slug)
                .bind(title)
                .bind(cat)
                .bind(content)
                .bind(&now_str)
                .execute(&self.pool)
                .await;
            }
        }

        // 4. Initial real v1.0.0 changelog entry ONLY if changelogs table is empty
        let cl_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM changelogs")
            .fetch_one(&self.pool)
            .await
            .unwrap_or(0);
        if cl_count == 0 {
            let today = Utc::now().format("%Y-%m-%d").to_string();
            let version = format!("v{}", env!("CARGO_PKG_VERSION"));
            let _ = sqlx::query(
                "INSERT INTO changelogs (version, title, category, release_date, summary, content_markdown, cover_image, status, created_by, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'published', 'admin', ?8, ?8)",
            )
            .bind(&version)
            .bind("Rilis Stabil Pertama (Stable Release)")
            .bind("Rilis Utama")
            .bind(&today)
            .bind("Rilis versi stabil pertama High School DxD Web API berbasis Rust (Axum + SQLx SQLite + Sysinfo).")
            .bind("- Endpoint real-time GET /api/stats & GET /health (CPU, RAM, Swap, Disk, Uptime, Process RSS)\n- Sistem Autentikasi User & Admin berbasis SQLite (SQLx async) + Argon2 (OTP nonaktif default jika SMTP kosong di config.rs)\n- Halaman Profil Pengguna dengan statistik pemakaian & riwayat request real-time\n- Struktur route modular per kategori (auth, user, docs, admin, other) & Kelola Changelog (published/draft) di Admin Panel")
            .bind("/assets/cover-rias.png")
            .bind(&now_str)
            .execute(&self.pool)
            .await;
        }

        Ok(())
    }

    // ── Auth & Users ──

    pub async fn register_user(
        &self,
        username: &str,
        email: &str,
        password: &str,
        display_name: Option<&str>,
        role: &str,
        otp_verified: bool,
    ) -> Result<UserPublic, String> {
        let uname = username.trim().to_string();
        let mail = email.trim().to_lowercase();
        if uname.len() < 3 {
            return Err("Username minimal 3 karakter.".to_string());
        }
        if !mail.contains('@') || mail.len() < 5 {
            return Err("Format email tidak valid.".to_string());
        }
        if password.len() < 6 {
            return Err("Password minimal 6 karakter.".to_string());
        }

        let dname = display_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or(&uname)
            .to_string();
        let pw_hash = hash_password_async(password.to_string()).await?;
        let now = Utc::now().to_rfc3339();
        let avatar = if role == "admin" {
            "/assets/avatar-rias.png"
        } else {
            "/assets/avatar-user.png"
        };

        let exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM users WHERE lower(username) = lower(?1) OR lower(email) = lower(?2)",
        )
        .bind(&uname)
        .bind(&mail)
        .fetch_one(&self.pool)
        .await
        .unwrap_or(0);
        if exists > 0 {
            return Err("Username atau email sudah terdaftar.".to_string());
        }

        let res = sqlx::query(
            "INSERT INTO users (username, display_name, email, password_hash, role, status, otp_verified, avatar_url, created_at, last_login)
             VALUES (?1, ?2, ?3, ?4, ?5, 'active', ?6, ?7, ?8, ?8)",
        )
        .bind(&uname)
        .bind(&dname)
        .bind(&mail)
        .bind(&pw_hash)
        .bind(role)
        .bind(i64::from(otp_verified))
        .bind(avatar)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Gagal mendaftarkan user: {e}"))?;

        let user_id = res.last_insert_rowid();

        let key_val = generate_api_key();
        let _ = sqlx::query(
            "INSERT INTO api_keys (user_id, name, key_value, status, requests_count, created_at)
             VALUES (?1, 'Default API Key', ?2, 'active', 0, ?3)",
        )
        .bind(user_id)
        .bind(&key_val)
        .bind(&now)
        .execute(&self.pool)
        .await;

        Ok(UserPublic {
            id: user_id,
            username: uname,
            display_name: dname,
            email: mail,
            role: role.to_string(),
            status: "active".to_string(),
            otp_verified,
            avatar_url: avatar.to_string(),
            created_at: now.clone(),
            last_login: Some(now),
        })
    }

    pub async fn authenticate_user(
        &self,
        identifier: &str,
        password: &str,
    ) -> Result<UserPublic, String> {
        let ident = identifier.trim();
        if ident.is_empty() || password.is_empty() {
            return Err("Username/email dan password wajib diisi.".to_string());
        }

        let row = sqlx::query(
            "SELECT id, username, display_name, email, role, status, otp_verified, avatar_url, created_at, last_login, password_hash
             FROM users WHERE lower(username) = lower(?1) OR lower(email) = lower(?1)",
        )
        .bind(ident)
        .fetch_optional(&self.pool)
        .await
        .map_err(|e| format!("DB error: {e}"))?;

        let Some(row) = row else {
            return Err("Username/email atau password salah.".to_string());
        };

        let mut user = map_user_public(&row).map_err(|e| format!("DB error: {e}"))?;
        let pw_hash: String = row
            .try_get("password_hash")
            .map_err(|e| format!("DB error: {e}"))?;

        if user.status != "active" {
            return Err("Akun Anda sedang dinonaktifkan oleh administrator.".to_string());
        }

        let password_owned = password.to_string();
        let verified =
            tokio::task::spawn_blocking(move || verify_password(&password_owned, &pw_hash))
                .await
                .unwrap_or(false);
        if !verified {
            return Err("Username/email atau password salah.".to_string());
        }

        let now = Utc::now().to_rfc3339();
        let _ = sqlx::query("UPDATE users SET last_login = ?1 WHERE id = ?2")
            .bind(&now)
            .bind(user.id)
            .execute(&self.pool)
            .await;
        user.last_login = Some(now);
        Ok(user)
    }

    pub async fn create_session(&self, user_id: i64, remember_me: bool) -> Result<String, String> {
        let token = generate_session_token();
        let now = Utc::now();
        let ttl_days = if remember_me { 30 } else { 1 };
        let expires = (now + Duration::days(ttl_days)).to_rfc3339();

        sqlx::query(
            "INSERT INTO sessions (token, user_id, remember_me, expires_at, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )
        .bind(&token)
        .bind(user_id)
        .bind(i64::from(remember_me))
        .bind(&expires)
        .bind(now.to_rfc3339())
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Gagal membuat sesi: {e}"))?;
        Ok(token)
    }

    pub async fn get_user_by_session(&self, token: &str) -> Option<UserPublic> {
        let now = Utc::now().to_rfc3339();
        let row = sqlx::query(
            "SELECT u.id, u.username, u.display_name, u.email, u.role, u.status, u.otp_verified, u.avatar_url, u.created_at, u.last_login
             FROM sessions s
             JOIN users u ON u.id = s.user_id
             WHERE s.token = ?1 AND s.expires_at > ?2 AND u.status = 'active'",
        )
        .bind(token)
        .bind(&now)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten()?;
        map_user_public(&row).ok()
    }

    pub async fn delete_session(&self, token: &str) {
        let _ = sqlx::query("DELETE FROM sessions WHERE token = ?1")
            .bind(token)
            .execute(&self.pool)
            .await;
    }

    pub async fn list_users(&self, query: Option<&str>) -> Vec<UserPublic> {
        let q = query.unwrap_or("").trim().to_lowercase();
        let rows = if q.is_empty() {
            sqlx::query(
                "SELECT id, username, display_name, email, role, status, otp_verified, avatar_url, created_at, last_login
                 FROM users ORDER BY id DESC",
            )
            .fetch_all(&self.pool)
            .await
        } else {
            let pattern = format!("%{q}%");
            sqlx::query(
                "SELECT id, username, display_name, email, role, status, otp_verified, avatar_url, created_at, last_login
                 FROM users
                 WHERE lower(username) LIKE ?1 OR lower(email) LIKE ?1 OR lower(display_name) LIKE ?1
                 ORDER BY id DESC",
            )
            .bind(&pattern)
            .fetch_all(&self.pool)
            .await
        };

        rows.unwrap_or_default()
            .iter()
            .filter_map(|r| map_user_public(r).ok())
            .collect()
    }

    pub async fn update_user(
        &self,
        id: i64,
        role: Option<&str>,
        status: Option<&str>,
        display_name: Option<&str>,
    ) -> Result<(), String> {
        let exists: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE id = ?1")
            .bind(id)
            .fetch_one(&self.pool)
            .await
            .map_err(|e| e.to_string())?;
        if exists == 0 {
            return Err("User tidak ditemukan.".to_string());
        }

        if let Some(r) = role {
            if r != "admin" && r != "user" {
                return Err("Role harus 'admin' atau 'user'.".to_string());
            }
            let avatar = if r == "admin" {
                "/assets/avatar-rias.png"
            } else {
                "/assets/avatar-user.png"
            };
            sqlx::query("UPDATE users SET role = ?1, avatar_url = ?2 WHERE id = ?3")
                .bind(r)
                .bind(avatar)
                .bind(id)
                .execute(&self.pool)
                .await
                .map_err(|e| e.to_string())?;
        }
        if let Some(s) = status {
            if s != "active" && s != "suspended" {
                return Err("Status harus 'active' atau 'suspended'.".to_string());
            }
            sqlx::query("UPDATE users SET status = ?1 WHERE id = ?2")
                .bind(s)
                .bind(id)
                .execute(&self.pool)
                .await
                .map_err(|e| e.to_string())?;
        }
        if let Some(d) = display_name {
            let trimmed = d.trim();
            if !trimmed.is_empty() {
                sqlx::query("UPDATE users SET display_name = ?1 WHERE id = ?2")
                    .bind(trimmed)
                    .bind(id)
                    .execute(&self.pool)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
        Ok(())
    }

    pub async fn delete_user(&self, id: i64) -> Result<(), String> {
        let res = sqlx::query("DELETE FROM users WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())?;
        if res.rows_affected() == 0 {
            return Err("User tidak ditemukan.".to_string());
        }
        Ok(())
    }

    // ── API Keys ──

    pub async fn list_user_keys(&self, user_id: i64) -> Vec<ApiKeyRecord> {
        let rows = sqlx::query(
            "SELECT k.id, k.user_id, u.username, u.role AS user_role, k.name, k.key_value, k.status,
                    k.requests_count, k.daily_requests_count, k.daily_reset_date, k.created_at, k.last_used_at
             FROM api_keys k
             JOIN users u ON u.id = k.user_id
             WHERE k.user_id = ?1
             ORDER BY k.id DESC",
        )
        .bind(user_id)
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        rows.iter().filter_map(|r| map_api_key(r).ok()).collect()
    }

    pub async fn list_all_keys(&self) -> Vec<ApiKeyRecord> {
        let rows = sqlx::query(
            "SELECT k.id, k.user_id, u.username, u.role AS user_role, k.name, k.key_value, k.status,
                    k.requests_count, k.daily_requests_count, k.daily_reset_date, k.created_at, k.last_used_at
             FROM api_keys k
             JOIN users u ON u.id = k.user_id
             ORDER BY k.id DESC",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        rows.iter().filter_map(|r| map_api_key(r).ok()).collect()
    }

    pub async fn create_api_key(&self, user_id: i64, name: &str) -> Result<ApiKeyRecord, String> {
        let clean_name = name.trim();
        if clean_name.is_empty() {
            return Err("Nama API Key tidak boleh kosong.".to_string());
        }
        let key_val = generate_api_key();
        let now = Utc::now().to_rfc3339();
        let (today, reset_at) = current_quota_day_wib();
        let res = sqlx::query(
            "INSERT INTO api_keys (user_id, name, key_value, status, requests_count, daily_requests_count, daily_reset_date, created_at)
             VALUES (?1, ?2, ?3, 'active', 0, 0, ?4, ?5)",
        )
        .bind(user_id)
        .bind(clean_name)
        .bind(&key_val)
        .bind(&today)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Gagal membuat API key: {e}"))?;

        let id = res.last_insert_rowid();
        let owner = sqlx::query("SELECT username, role FROM users WHERE id = ?1")
            .bind(user_id)
            .fetch_optional(&self.pool)
            .await
            .ok()
            .flatten();
        let username = owner
            .as_ref()
            .and_then(|r| r.try_get::<String, _>("username").ok())
            .unwrap_or_else(|| "unknown".to_string());
        let is_unlimited = owner
            .as_ref()
            .and_then(|r| r.try_get::<String, _>("role").ok())
            .map(|role| role == "admin")
            .unwrap_or(false);

        Ok(ApiKeyRecord {
            id,
            user_id,
            username,
            name: clean_name.to_string(),
            key_value: key_val,
            status: "active".to_string(),
            requests_count: 0,
            daily_requests_count: 0,
            daily_limit: if is_unlimited {
                None
            } else {
                Some(DAILY_API_KEY_LIMIT)
            },
            daily_remaining: if is_unlimited {
                None
            } else {
                Some(DAILY_API_KEY_LIMIT)
            },
            daily_reset_at: reset_at,
            is_unlimited,
            created_at: now,
            last_used_at: None,
        })
    }

    pub async fn reset_api_key(&self, key_id: i64) -> Result<String, String> {
        let new_val = generate_api_key();
        let res =
            sqlx::query("UPDATE api_keys SET key_value = ?1, status = 'active' WHERE id = ?2")
                .bind(&new_val)
                .bind(key_id)
                .execute(&self.pool)
                .await
                .map_err(|e| e.to_string())?;
        if res.rows_affected() == 0 {
            return Err("API Key tidak ditemukan.".to_string());
        }
        Ok(new_val)
    }

    pub async fn delete_api_key(
        &self,
        key_id: i64,
        owner_filter: Option<i64>,
    ) -> Result<(), String> {
        let res = if let Some(uid) = owner_filter {
            sqlx::query("DELETE FROM api_keys WHERE id = ?1 AND user_id = ?2")
                .bind(key_id)
                .bind(uid)
                .execute(&self.pool)
                .await
                .map_err(|e| e.to_string())?
        } else {
            sqlx::query("DELETE FROM api_keys WHERE id = ?1")
                .bind(key_id)
                .execute(&self.pool)
                .await
                .map_err(|e| e.to_string())?
        };
        if res.rows_affected() == 0 {
            return Err("API Key tidak ditemukan.".to_string());
        }
        Ok(())
    }

    /// Validates an active API Key and atomically consumes 1 request from its daily quota.
    /// - Non-admin keys have a fixed cap of 1000 requests/day (non-stackable; resets to 0 at 00:00 WIB).
    /// - Admin keys have unlimited requests (still tracked in `requests_count` and `daily_requests_count`).
    pub async fn consume_api_key_quota(&self, key_value: &str) -> ApiKeyQuotaCheck {
        let now = Utc::now().to_rfc3339();
        let (today, reset_at) = current_quota_day_wib();

        let row = sqlx::query(
            "SELECT k.id, u.username, u.role, u.status AS user_status, k.status AS key_status
             FROM api_keys k
             JOIN users u ON u.id = k.user_id
             WHERE k.key_value = ?1",
        )
        .bind(key_value)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten();

        let Some(row) = row else {
            return ApiKeyQuotaCheck::Invalid;
        };

        let key_id: i64 = match row.try_get("id") {
            Ok(v) => v,
            Err(_) => return ApiKeyQuotaCheck::Invalid,
        };
        let username: String = row.try_get("username").unwrap_or_default();
        let role: String = row.try_get("role").unwrap_or_default();
        let user_status: String = row.try_get("user_status").unwrap_or_default();
        let key_status: String = row.try_get("key_status").unwrap_or_default();

        if key_status != "active" || user_status != "active" {
            return ApiKeyQuotaCheck::Invalid;
        }

        if role == "admin" {
            let _ = sqlx::query(
                "UPDATE api_keys
                 SET requests_count = requests_count + 1,
                     daily_requests_count = CASE WHEN daily_reset_date = ?1 THEN daily_requests_count + 1 ELSE 1 END,
                     daily_reset_date = ?1,
                     last_used_at = ?2
                 WHERE id = ?3",
            )
            .bind(&today)
            .bind(&now)
            .bind(key_id)
            .execute(&self.pool)
            .await;

            let used: i64 =
                sqlx::query_scalar("SELECT daily_requests_count FROM api_keys WHERE id = ?1")
                    .bind(key_id)
                    .fetch_one(&self.pool)
                    .await
                    .unwrap_or(1);

            return ApiKeyQuotaCheck::Allowed {
                username,
                is_unlimited: true,
                limit: None,
                used,
                remaining: None,
                reset_at,
            };
        }

        // Atomic check-and-increment for regular users (hard cap 1000/day, zero rollover at 00:00 WIB)
        let updated = sqlx::query(
            "UPDATE api_keys
             SET requests_count = requests_count + 1,
                 daily_requests_count = CASE WHEN daily_reset_date = ?1 THEN daily_requests_count + 1 ELSE 1 END,
                 daily_reset_date = ?1,
                 last_used_at = ?2
             WHERE id = ?3
               AND status = 'active'
               AND (daily_reset_date != ?1 OR daily_requests_count < ?4)",
        )
        .bind(&today)
        .bind(&now)
        .bind(key_id)
        .bind(DAILY_API_KEY_LIMIT)
        .execute(&self.pool)
        .await;

        let rows_affected = updated.map(|r| r.rows_affected()).unwrap_or(0);
        if rows_affected == 0 {
            return ApiKeyQuotaCheck::LimitExceeded {
                username,
                limit: DAILY_API_KEY_LIMIT,
                used: DAILY_API_KEY_LIMIT,
                reset_at,
            };
        }

        let used: i64 =
            sqlx::query_scalar("SELECT daily_requests_count FROM api_keys WHERE id = ?1")
                .bind(key_id)
                .fetch_one(&self.pool)
                .await
                .unwrap_or(1);
        let remaining = (DAILY_API_KEY_LIMIT - used).max(0);

        ApiKeyQuotaCheck::Allowed {
            username,
            is_unlimited: false,
            limit: Some(DAILY_API_KEY_LIMIT),
            used,
            remaining: Some(remaining),
            reset_at,
        }
    }

    pub async fn touch_api_key(&self, bearer_token: &str) -> Option<String> {
        let now = Utc::now().to_rfc3339();
        let row = sqlx::query(
            "SELECT k.id, u.username FROM api_keys k JOIN users u ON u.id = k.user_id
             WHERE k.key_value = ?1 AND k.status = 'active' AND u.status = 'active'",
        )
        .bind(bearer_token)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten()?;

        let key_id: i64 = row.try_get("id").ok()?;
        let username: String = row.try_get("username").ok()?;

        let _ = sqlx::query(
            "UPDATE api_keys SET requests_count = requests_count + 1, last_used_at = ?1 WHERE id = ?2",
        )
        .bind(&now)
        .bind(key_id)
        .execute(&self.pool)
        .await;

        Some(username)
    }

    // ── Endpoints Catalog ──

    pub async fn list_endpoints(&self, query: Option<&str>) -> Vec<EndpointRecord> {
        let q = query.unwrap_or("").trim().to_lowercase();
        let rows = sqlx::query(
            "SELECT id, method, path, category, summary, description, auth_required, status, sample_response, request_params, request_headers, request_body, updated_at
             FROM endpoints ORDER BY id ASC",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        rows.iter()
            .filter_map(|r| map_endpoint(r).ok())
            .filter(|ep| {
                q.is_empty()
                    || ep.path.to_lowercase().contains(&q)
                    || ep.summary.to_lowercase().contains(&q)
                    || ep.category.to_lowercase().contains(&q)
                    || ep.method.to_lowercase().contains(&q)
            })
            .collect()
    }

    pub async fn get_endpoint_by_id(&self, id: i64) -> Option<EndpointRecord> {
        let row = sqlx::query(
            "SELECT id, method, path, category, summary, description, auth_required, status, sample_response, request_params, request_headers, request_body, updated_at
             FROM endpoints WHERE id = ?1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten()?;

        map_endpoint(&row).ok()
    }

    pub async fn create_endpoint(
        &self,
        payload: &EndpointPayload,
    ) -> Result<EndpointRecord, String> {
        let method = payload.method.trim().to_uppercase();
        let path = payload.path.trim().to_string();
        if path.is_empty() || !path.starts_with('/') {
            return Err("Path endpoint harus diawali dengan '/'.".to_string());
        }
        let status = normalize_endpoint_status(&payload.status)?;
        let params_json = serde_json::to_string(&payload.request_params)
            .map_err(|e| format!("Gagal memformat request_params: {e}"))?;
        let headers_json = serde_json::to_string(&payload.request_headers)
            .map_err(|e| format!("Gagal memformat request_headers: {e}"))?;
        let now = Utc::now().to_rfc3339();

        let res = sqlx::query(
            "INSERT INTO endpoints (method, path, category, summary, description, auth_required, status, sample_response, request_params, request_headers, request_body, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        )
        .bind(&method)
        .bind(&path)
        .bind(payload.category.trim())
        .bind(payload.summary.trim())
        .bind(payload.description.trim())
        .bind(i64::from(payload.auth_required))
        .bind(&status)
        .bind(&payload.sample_response)
        .bind(&params_json)
        .bind(&headers_json)
        .bind(&payload.request_body)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| e.to_string())?;

        let id = res.last_insert_rowid();
        Ok(EndpointRecord {
            id,
            method,
            path,
            category: payload.category.trim().to_string(),
            summary: payload.summary.trim().to_string(),
            description: payload.description.trim().to_string(),
            auth_required: payload.auth_required,
            status,
            sample_response: payload.sample_response.clone(),
            request_params: payload.request_params.clone(),
            request_headers: payload.request_headers.clone(),
            request_body: payload.request_body.clone(),
            updated_at: now,
        })
    }

    pub async fn update_endpoint(&self, id: i64, payload: &EndpointPayload) -> Result<(), String> {
        let path = payload.path.trim();
        if path.is_empty() || !path.starts_with('/') {
            return Err("Path endpoint harus diawali dengan '/'.".to_string());
        }
        let status = normalize_endpoint_status(&payload.status)?;
        let params_json = serde_json::to_string(&payload.request_params)
            .map_err(|e| format!("Gagal memformat request_params: {e}"))?;
        let headers_json = serde_json::to_string(&payload.request_headers)
            .map_err(|e| format!("Gagal memformat request_headers: {e}"))?;
        let now = Utc::now().to_rfc3339();

        let res = sqlx::query(
            "UPDATE endpoints
             SET method=?1, path=?2, category=?3, summary=?4, description=?5, auth_required=?6, status=?7, sample_response=?8, request_params=?9, request_headers=?10, request_body=?11, updated_at=?12
             WHERE id=?13",
        )
        .bind(payload.method.trim().to_uppercase())
        .bind(path)
        .bind(payload.category.trim())
        .bind(payload.summary.trim())
        .bind(payload.description.trim())
        .bind(i64::from(payload.auth_required))
        .bind(&status)
        .bind(&payload.sample_response)
        .bind(&params_json)
        .bind(&headers_json)
        .bind(&payload.request_body)
        .bind(&now)
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| e.to_string())?;

        if res.rows_affected() == 0 {
            return Err("Endpoint tidak ditemukan.".to_string());
        }
        Ok(())
    }

    pub async fn delete_endpoint(&self, id: i64) -> Result<(), String> {
        let res = sqlx::query("DELETE FROM endpoints WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())?;
        if res.rows_affected() == 0 {
            return Err("Endpoint tidak ditemukan.".to_string());
        }
        Ok(())
    }

    // ── Docs Content ──

    pub async fn list_docs(&self) -> Vec<DocArticleRecord> {
        let rows = sqlx::query(
            "SELECT id, slug, title, category, content, version, updated_at FROM docs_articles ORDER BY id ASC",
        )
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        rows.iter()
            .filter_map(|r| {
                Some(DocArticleRecord {
                    id: r.try_get("id").ok()?,
                    slug: r.try_get("slug").ok()?,
                    title: r.try_get("title").ok()?,
                    category: r.try_get("category").ok()?,
                    content: r.try_get("content").ok()?,
                    version: r.try_get("version").ok()?,
                    updated_at: r.try_get("updated_at").ok()?,
                })
            })
            .collect()
    }

    pub async fn create_doc(
        &self,
        payload: &DocArticlePayload,
    ) -> Result<DocArticleRecord, String> {
        let now = Utc::now().to_rfc3339();
        let res = sqlx::query(
            "INSERT INTO docs_articles (slug, title, category, content, version, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )
        .bind(payload.slug.trim())
        .bind(payload.title.trim())
        .bind(payload.category.trim())
        .bind(payload.content.trim())
        .bind(payload.version.trim())
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Gagal menyimpan artikel docs: {e}"))?;

        let id = res.last_insert_rowid();
        Ok(DocArticleRecord {
            id,
            slug: payload.slug.trim().to_string(),
            title: payload.title.trim().to_string(),
            category: payload.category.trim().to_string(),
            content: payload.content.trim().to_string(),
            version: payload.version.trim().to_string(),
            updated_at: now,
        })
    }

    pub async fn update_doc(&self, id: i64, payload: &DocArticlePayload) -> Result<(), String> {
        let now = Utc::now().to_rfc3339();
        let res = sqlx::query(
            "UPDATE docs_articles SET slug=?1, title=?2, category=?3, content=?4, version=?5, updated_at=?6 WHERE id=?7",
        )
        .bind(payload.slug.trim())
        .bind(payload.title.trim())
        .bind(payload.category.trim())
        .bind(payload.content.trim())
        .bind(payload.version.trim())
        .bind(&now)
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| e.to_string())?;
        if res.rows_affected() == 0 {
            return Err("Artikel dokumentasi tidak ditemukan.".to_string());
        }
        Ok(())
    }

    pub async fn delete_doc(&self, id: i64) -> Result<(), String> {
        let res = sqlx::query("DELETE FROM docs_articles WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())?;
        if res.rows_affected() == 0 {
            return Err("Artikel dokumentasi tidak ditemukan.".to_string());
        }
        Ok(())
    }

    // ── Request Logs & Admin Activities ──

    pub async fn insert_request_log(
        &self,
        method: &str,
        endpoint: &str,
        username: &str,
        status_code: u16,
        duration_ms: u128,
        bytes_sent: usize,
    ) {
        let now = Utc::now().to_rfc3339();
        let _ = sqlx::query(
            "INSERT INTO request_logs (timestamp, method, endpoint, username, status_code, duration_ms, bytes_sent)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(&now)
        .bind(method)
        .bind(endpoint)
        .bind(username)
        .bind(i64::from(status_code))
        .bind(duration_ms as i64)
        .bind(bytes_sent as i64)
        .execute(&self.pool)
        .await;
    }

    pub async fn list_request_logs(
        &self,
        limit: i64,
        filter: Option<&str>,
    ) -> Vec<RequestLogRecord> {
        let q = filter.unwrap_or("").trim().to_lowercase();
        let rows = if q.is_empty() {
            sqlx::query(
                "SELECT id, timestamp, method, endpoint, username, status_code, duration_ms, bytes_sent
                 FROM request_logs ORDER BY id DESC LIMIT ?1",
            )
            .bind(limit)
            .fetch_all(&self.pool)
            .await
        } else {
            let pattern = format!("%{q}%");
            sqlx::query(
                "SELECT id, timestamp, method, endpoint, username, status_code, duration_ms, bytes_sent
                 FROM request_logs
                 WHERE lower(endpoint) LIKE ?1
                    OR lower(username) LIKE ?1
                    OR lower(method) LIKE ?1
                    OR CAST(status_code AS TEXT) LIKE ?1
                 ORDER BY id DESC LIMIT ?2",
            )
            .bind(&pattern)
            .bind(limit)
            .fetch_all(&self.pool)
            .await
        };

        rows.unwrap_or_default()
            .iter()
            .filter_map(|r| map_request_log(r).ok())
            .collect()
    }

    pub async fn log_admin_activity(&self, actor: &str, action: &str, icon_type: &str) {
        let now = Utc::now().to_rfc3339();
        let _ = sqlx::query(
            "INSERT INTO admin_activities (actor, action, icon_type, created_at) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(actor)
        .bind(action)
        .bind(icon_type)
        .bind(&now)
        .execute(&self.pool)
        .await;
    }

    pub async fn list_admin_activities(&self, limit: i64) -> Vec<AdminActivityRecord> {
        let rows = sqlx::query(
            "SELECT id, actor, action, icon_type, created_at
             FROM admin_activities ORDER BY id DESC LIMIT ?1",
        )
        .bind(limit)
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default();

        rows.iter()
            .filter_map(|r| {
                Some(AdminActivityRecord {
                    id: r.try_get("id").ok()?,
                    actor: r.try_get("actor").ok()?,
                    action: r.try_get("action").ok()?,
                    icon_type: r.try_get("icon_type").ok()?,
                    created_at: r.try_get("created_at").ok()?,
                })
            })
            .collect()
    }

    // ── Admin Dashboard Aggregated Overview (100% REAL SQLite & sysinfo Data) ──

    pub async fn get_admin_overview(&self) -> AdminOverview {
        let now = Utc::now();
        let seven_days_ago = (now - Duration::days(6)).format("%Y-%m-%d").to_string();

        let total_users: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
            .fetch_one(&self.pool)
            .await
            .unwrap_or(0);
        let total_endpoints: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM endpoints")
            .fetch_one(&self.pool)
            .await
            .unwrap_or(0);
        let active_api_keys: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM api_keys WHERE status = 'active'")
                .fetch_one(&self.pool)
                .await
                .unwrap_or(0);
        let logged_bytes_raw: i64 =
            sqlx::query_scalar("SELECT COALESCE(SUM(bytes_sent), 0) FROM request_logs")
                .fetch_one(&self.pool)
                .await
                .unwrap_or(0);
        let logged_bytes = logged_bytes_raw.max(0) as u64;

        let ok_2xx: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM request_logs WHERE status_code >= 200 AND status_code < 300",
        )
        .fetch_one(&self.pool)
        .await
        .unwrap_or(0);
        let bad_400: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM request_logs WHERE status_code = 400 OR status_code = 404",
        )
        .fetch_one(&self.pool)
        .await
        .unwrap_or(0);
        let unauth_401: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM request_logs WHERE status_code = 401 OR status_code = 403",
        )
        .fetch_one(&self.pool)
        .await
        .unwrap_or(0);
        let err_500: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM request_logs WHERE status_code >= 500")
                .fetch_one(&self.pool)
                .await
                .unwrap_or(0);

        let mut day_counts: HashMap<String, i64> = HashMap::new();
        if let Ok(rows) = sqlx::query(
            "SELECT substr(timestamp, 1, 10) AS day, COUNT(*) AS cnt FROM request_logs
             WHERE substr(timestamp, 1, 10) >= ?1
             GROUP BY day",
        )
        .bind(&seven_days_ago)
        .fetch_all(&self.pool)
        .await
        {
            for r in rows {
                if let (Ok(d), Ok(c)) = (r.try_get::<String, _>("day"), r.try_get::<i64, _>("cnt"))
                {
                    day_counts.insert(d, c);
                }
            }
        }

        let raw_total = ok_2xx + bad_400 + unauth_401 + err_500;
        let pct = |n: i64| {
            if raw_total == 0 {
                0.0
            } else {
                ((n as f64 / raw_total as f64) * 1000.0).round() / 10.0
            }
        };

        let daily_requests = build_daily_requests(now, &day_counts);
        let recent_requests = self.list_request_logs(8, None).await;
        let admin_activities = self.list_admin_activities(6).await;
        let server_usage = tokio::task::spawn_blocking(collect_hardware_usage)
            .await
            .unwrap_or_else(|_| collect_hardware_usage());

        AdminOverview {
            total_users,
            total_endpoints,
            active_api_keys,
            total_traffic_human: format_bytes_short(logged_bytes),
            total_traffic_bytes: logged_bytes,
            daily_requests,
            status_breakdown: StatusBreakdown {
                total: raw_total,
                ok_2xx,
                bad_400,
                unauth_401,
                err_500,
                ok_pct: pct(ok_2xx),
                bad_pct: pct(bad_400),
                unauth_pct: pct(unauth_401),
                err_pct: pct(err_500),
            },
            server_usage,
            recent_requests,
            admin_activities,
        }
    }

    // ── Changelogs CRUD ──

    pub async fn list_changelogs(
        &self,
        category: Option<&str>,
        query: Option<&str>,
        published_only: bool,
    ) -> Vec<ChangelogRecord> {
        let cat = category.unwrap_or("").trim().to_lowercase();
        let q = query.unwrap_or("").trim().to_lowercase();

        let sql = if published_only {
            "SELECT id, version, title, category, release_date, summary, content_markdown, cover_image, status, created_by, created_at, updated_at
             FROM changelogs WHERE status = 'published' ORDER BY release_date DESC, id DESC"
        } else {
            "SELECT id, version, title, category, release_date, summary, content_markdown, cover_image, status, created_by, created_at, updated_at
             FROM changelogs ORDER BY release_date DESC, id DESC"
        };

        let rows = sqlx::query(sql)
            .fetch_all(&self.pool)
            .await
            .unwrap_or_default();

        rows.iter()
            .filter_map(|r| map_changelog(r).ok())
            .filter(|c| {
                let cat_ok = cat.is_empty()
                    || cat == "all"
                    || cat == "semua"
                    || c.category.to_lowercase() == cat;
                let q_ok = q.is_empty()
                    || c.version.to_lowercase().contains(&q)
                    || c.title.to_lowercase().contains(&q)
                    || c.summary.to_lowercase().contains(&q)
                    || c.content_markdown.to_lowercase().contains(&q);
                cat_ok && q_ok
            })
            .collect()
    }

    pub async fn get_changelog_by_id(&self, id: i64) -> Option<ChangelogRecord> {
        let row = sqlx::query(
            "SELECT id, version, title, category, release_date, summary, content_markdown, cover_image, status, created_by, created_at, updated_at
             FROM changelogs WHERE id = ?1",
        )
        .bind(id)
        .fetch_optional(&self.pool)
        .await
        .ok()
        .flatten()?;
        map_changelog(&row).ok()
    }

    pub async fn get_changelog_by_slug(
        &self,
        slug: &str,
        published_only: bool,
    ) -> Option<ChangelogRecord> {
        let cleaned = slug.trim();
        if cleaned.is_empty() {
            return None;
        }

        if let Ok(id) = cleaned.parse::<i64>() {
            let sql = if published_only {
                "SELECT id, version, title, category, release_date, summary, content_markdown, cover_image, status, created_by, created_at, updated_at
                 FROM changelogs WHERE id = ?1 AND status = 'published'"
            } else {
                "SELECT id, version, title, category, release_date, summary, content_markdown, cover_image, status, created_by, created_at, updated_at
                 FROM changelogs WHERE id = ?1"
            };
            if let Ok(Some(row)) = sqlx::query(sql).bind(id).fetch_optional(&self.pool).await {
                return map_changelog(&row).ok();
            }
        }

        let sql = if published_only {
            "SELECT id, version, title, category, release_date, summary, content_markdown, cover_image, status, created_by, created_at, updated_at
             FROM changelogs WHERE lower(version) = lower(?1) AND status = 'published' ORDER BY id DESC LIMIT 1"
        } else {
            "SELECT id, version, title, category, release_date, summary, content_markdown, cover_image, status, created_by, created_at, updated_at
             FROM changelogs WHERE lower(version) = lower(?1) ORDER BY id DESC LIMIT 1"
        };

        let row = sqlx::query(sql)
            .bind(cleaned)
            .fetch_optional(&self.pool)
            .await
            .ok()
            .flatten()?;
        map_changelog(&row).ok()
    }

    pub async fn create_changelog(
        &self,
        actor: &str,
        payload: &ChangelogPayload,
    ) -> Result<ChangelogRecord, String> {
        let version = payload.version.trim();
        let title = payload.title.trim();
        if version.is_empty() || title.is_empty() {
            return Err("Versi dan judul changelog wajib diisi.".to_string());
        }
        let status = normalize_changelog_status(&payload.status)?;
        let category = if payload.category.trim().is_empty() {
            "Rilis Utama"
        } else {
            payload.category.trim()
        };
        let release_date = if payload.release_date.trim().is_empty() {
            Utc::now().format("%Y-%m-%d").to_string()
        } else {
            payload.release_date.trim().to_string()
        };
        let cover = if payload.cover_image.trim().is_empty() {
            "/assets/cover-rias.png"
        } else {
            payload.cover_image.trim()
        };
        let now = Utc::now().to_rfc3339();

        let res = sqlx::query(
            "INSERT INTO changelogs (version, title, category, release_date, summary, content_markdown, cover_image, status, created_by, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?10)",
        )
        .bind(version)
        .bind(title)
        .bind(category)
        .bind(&release_date)
        .bind(payload.summary.trim())
        .bind(payload.content_markdown.trim())
        .bind(cover)
        .bind(&status)
        .bind(actor)
        .bind(&now)
        .execute(&self.pool)
        .await
        .map_err(|e| format!("Gagal menyimpan changelog: {e}"))?;

        let id = res.last_insert_rowid();
        Ok(ChangelogRecord {
            id,
            version: version.to_string(),
            title: title.to_string(),
            category: category.to_string(),
            release_date,
            summary: payload.summary.trim().to_string(),
            content_markdown: payload.content_markdown.trim().to_string(),
            cover_image: cover.to_string(),
            status,
            created_by: actor.to_string(),
            created_at: now.clone(),
            updated_at: now,
        })
    }

    pub async fn update_changelog(
        &self,
        id: i64,
        payload: &ChangelogPayload,
    ) -> Result<(), String> {
        let version = payload.version.trim();
        let title = payload.title.trim();
        if version.is_empty() || title.is_empty() {
            return Err("Versi dan judul changelog wajib diisi.".to_string());
        }
        let status = normalize_changelog_status(&payload.status)?;
        let category = if payload.category.trim().is_empty() {
            "Rilis Utama"
        } else {
            payload.category.trim()
        };
        let cover = if payload.cover_image.trim().is_empty() {
            "/assets/cover-rias.png"
        } else {
            payload.cover_image.trim()
        };
        let now = Utc::now().to_rfc3339();

        let res = sqlx::query(
            "UPDATE changelogs
             SET version=?1, title=?2, category=?3, release_date=?4, summary=?5, content_markdown=?6, cover_image=?7, status=?8, updated_at=?9
             WHERE id=?10",
        )
        .bind(version)
        .bind(title)
        .bind(category)
        .bind(payload.release_date.trim())
        .bind(payload.summary.trim())
        .bind(payload.content_markdown.trim())
        .bind(cover)
        .bind(&status)
        .bind(&now)
        .bind(id)
        .execute(&self.pool)
        .await
        .map_err(|e| e.to_string())?;

        if res.rows_affected() == 0 {
            return Err("Changelog tidak ditemukan.".to_string());
        }
        Ok(())
    }

    pub async fn delete_changelog(&self, id: i64) -> Result<(), String> {
        let res = sqlx::query("DELETE FROM changelogs WHERE id = ?1")
            .bind(id)
            .execute(&self.pool)
            .await
            .map_err(|e| e.to_string())?;
        if res.rows_affected() == 0 {
            return Err("Changelog tidak ditemukan.".to_string());
        }
        Ok(())
    }

    // ── User Profile & Personal Live Stats ──

    pub async fn update_user_profile(
        &self,
        user_id: i64,
        payload: &UpdateProfilePayload,
    ) -> Result<UserPublic, String> {
        if let Some(ref dname) = payload.display_name {
            let trimmed = dname.trim();
            if trimmed.len() >= 2 {
                sqlx::query("UPDATE users SET display_name = ?1 WHERE id = ?2")
                    .bind(trimmed)
                    .bind(user_id)
                    .execute(&self.pool)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
        if let Some(ref mail) = payload.email {
            let clean = mail.trim().to_lowercase();
            if !clean.contains('@') || clean.len() < 5 {
                return Err("Format email tidak valid.".to_string());
            }
            let clash: i64 = sqlx::query_scalar(
                "SELECT COUNT(*) FROM users WHERE lower(email) = lower(?1) AND id != ?2",
            )
            .bind(&clean)
            .bind(user_id)
            .fetch_one(&self.pool)
            .await
            .unwrap_or(0);
            if clash > 0 {
                return Err("Email sudah digunakan akun lain.".to_string());
            }
            sqlx::query("UPDATE users SET email = ?1 WHERE id = ?2")
                .bind(&clean)
                .bind(user_id)
                .execute(&self.pool)
                .await
                .map_err(|e| e.to_string())?;
        }
        if let Some(ref av) = payload.avatar_url {
            let trimmed = av.trim();
            if (trimmed.starts_with("/assets/") || trimmed.starts_with("/images/"))
                && !trimmed.contains("..")
            {
                sqlx::query("UPDATE users SET avatar_url = ?1 WHERE id = ?2")
                    .bind(trimmed)
                    .bind(user_id)
                    .execute(&self.pool)
                    .await
                    .map_err(|e| e.to_string())?;
            }
        }
        if let Some(ref new_pw) = payload.new_password
            && !new_pw.is_empty()
        {
            if new_pw.len() < 6 {
                return Err("Password baru minimal 6 karakter.".to_string());
            }
            let current_hash: String =
                sqlx::query_scalar("SELECT password_hash FROM users WHERE id = ?1")
                    .bind(user_id)
                    .fetch_one(&self.pool)
                    .await
                    .map_err(|e| e.to_string())?;
            let current_pw = payload.current_password.clone().unwrap_or_default();
            let verified =
                tokio::task::spawn_blocking(move || verify_password(&current_pw, &current_hash))
                    .await
                    .unwrap_or(false);
            if !verified {
                return Err("Password saat ini tidak cocok.".to_string());
            }
            let new_hash = hash_password_async(new_pw.clone()).await?;
            sqlx::query("UPDATE users SET password_hash = ?1 WHERE id = ?2")
                .bind(&new_hash)
                .bind(user_id)
                .execute(&self.pool)
                .await
                .map_err(|e| e.to_string())?;
        }

        let row = sqlx::query(
            "SELECT id, username, display_name, email, role, status, otp_verified, avatar_url, created_at, last_login
             FROM users WHERE id = ?1",
        )
        .bind(user_id)
        .fetch_one(&self.pool)
        .await
        .map_err(|e| format!("Gagal memuat profil: {e}"))?;

        map_user_public(&row).map_err(|e| format!("Gagal memuat profil: {e}"))
    }

    pub async fn get_user_profile_stats(
        &self,
        user: UserPublic,
        server_uptime_sec: u64,
    ) -> ProfileStatsResponse {
        let now = Utc::now();
        let seven_days_ago = (now - Duration::days(6)).format("%Y-%m-%d").to_string();

        let total_requests: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM request_logs WHERE username = ?1")
                .bind(&user.username)
                .fetch_one(&self.pool)
                .await
                .unwrap_or(0);
        let total_bytes_raw: i64 = sqlx::query_scalar(
            "SELECT COALESCE(SUM(bytes_sent), 0) FROM request_logs WHERE username = ?1",
        )
        .bind(&user.username)
        .fetch_one(&self.pool)
        .await
        .unwrap_or(0);
        let total_bytes = total_bytes_raw.max(0) as u64;

        let mut day_counts: HashMap<String, i64> = HashMap::new();
        if let Ok(rows) = sqlx::query(
            "SELECT substr(timestamp, 1, 10) AS day, COUNT(*) AS cnt FROM request_logs
             WHERE username = ?1 AND substr(timestamp, 1, 10) >= ?2
             GROUP BY day",
        )
        .bind(&user.username)
        .bind(&seven_days_ago)
        .fetch_all(&self.pool)
        .await
        {
            for r in rows {
                if let (Ok(d), Ok(c)) = (r.try_get::<String, _>("day"), r.try_get::<i64, _>("cnt"))
                {
                    day_counts.insert(d, c);
                }
            }
        }

        let recent_activities: Vec<RequestLogRecord> = sqlx::query(
            "SELECT id, timestamp, method, endpoint, username, status_code, duration_ms, bytes_sent
             FROM request_logs WHERE username = ?1 ORDER BY id DESC LIMIT 20",
        )
        .bind(&user.username)
        .fetch_all(&self.pool)
        .await
        .unwrap_or_default()
        .iter()
        .filter_map(|r| map_request_log(r).ok())
        .collect();

        let daily_requests = build_daily_requests(now, &day_counts);
        let api_keys = self.list_user_keys(user.id).await;
        let api_keys_count = api_keys.len();

        ProfileStatsResponse {
            user,
            total_requests,
            total_traffic_human: format_bytes_short(total_bytes),
            total_traffic_bytes: total_bytes,
            server_uptime: format_uptime_id(server_uptime_sec),
            api_keys_count,
            daily_requests,
            recent_activities,
            api_keys,
        }
    }

    pub async fn export_backup_json(&self) -> Value {
        let users = self.list_users(None).await;
        let api_keys = self.list_all_keys().await;
        let endpoints = self.list_endpoints(None).await;
        let docs_articles = self.list_docs().await;
        let changelogs = self.list_changelogs(None, None, false).await;
        let recent_logs = self.list_request_logs(200, None).await;
        let admin_activities = self.list_admin_activities(100).await;

        json!({
            "exported_at": Utc::now().to_rfc3339(),
            "service": "highschool-dxd-api",
            "users": users,
            "api_keys": api_keys,
            "endpoints": endpoints,
            "docs_articles": docs_articles,
            "changelogs": changelogs,
            "recent_logs": recent_logs,
            "admin_activities": admin_activities,
        })
    }
}

fn is_default_json_array(raw: &str) -> bool {
    let trimmed = raw.trim();
    trimmed.is_empty() || trimmed == "[]"
}

fn normalize_changelog_status(raw: &str) -> Result<String, String> {
    let status = if raw.trim().is_empty() {
        "published"
    } else {
        raw.trim()
    };
    if status != "published" && status != "draft" {
        return Err("Status changelog harus 'published' atau 'draft'.".to_string());
    }
    Ok(status.to_string())
}

fn normalize_endpoint_status(raw: &str) -> Result<String, String> {
    let status = if raw.trim().is_empty() {
        "active"
    } else {
        raw.trim()
    };
    if status != "active" && status != "deprecated" && status != "maintenance" {
        return Err(
            "Status endpoint harus 'active', 'deprecated', atau 'maintenance'.".to_string(),
        );
    }
    Ok(status.to_string())
}

fn build_daily_requests(
    now: chrono::DateTime<Utc>,
    day_counts: &HashMap<String, i64>,
) -> Vec<DailyRequestPoint> {
    let id_months = [
        "Jan", "Feb", "Mar", "Apr", "Mei", "Jun", "Jul", "Agu", "Sep", "Okt", "Nov", "Des",
    ];
    let mut daily_requests = Vec::with_capacity(7);
    for i in 0..7 {
        let day = now - Duration::days(6 - i);
        let iso_day = day.format("%Y-%m-%d").to_string();
        let month_idx = (day.format("%m").to_string().parse::<usize>().unwrap_or(1)) - 1;
        let month_name = id_months[month_idx.min(11)];
        let day_num = day.format("%-d").to_string();
        let year_num = day.format("%Y").to_string();
        let count = *day_counts.get(&iso_day).unwrap_or(&0);
        daily_requests.push(DailyRequestPoint {
            label: format!("{day_num} {month_name}"),
            full_date: format!("{day_num} {month_name} {year_num}"),
            count,
        });
    }
    daily_requests
}

fn map_user_public(r: &SqliteRow) -> Result<UserPublic, sqlx::Error> {
    Ok(UserPublic {
        id: r.try_get("id")?,
        username: r.try_get("username")?,
        display_name: r.try_get("display_name")?,
        email: r.try_get("email")?,
        role: r.try_get("role")?,
        status: r.try_get("status")?,
        otp_verified: r.try_get::<i64, _>("otp_verified")? != 0,
        avatar_url: r.try_get("avatar_url")?,
        created_at: r.try_get("created_at")?,
        last_login: r.try_get("last_login")?,
    })
}

fn map_changelog(r: &SqliteRow) -> Result<ChangelogRecord, sqlx::Error> {
    Ok(ChangelogRecord {
        id: r.try_get("id")?,
        version: r.try_get("version")?,
        title: r.try_get("title")?,
        category: r.try_get("category")?,
        release_date: r.try_get("release_date")?,
        summary: r.try_get("summary")?,
        content_markdown: r.try_get("content_markdown")?,
        cover_image: r.try_get("cover_image")?,
        status: r.try_get("status")?,
        created_by: r.try_get("created_by")?,
        created_at: r.try_get("created_at")?,
        updated_at: r.try_get("updated_at")?,
    })
}

fn map_api_key(r: &SqliteRow) -> Result<ApiKeyRecord, sqlx::Error> {
    let (today, reset_at) = current_quota_day_wib();
    let user_role: String = r
        .try_get("user_role")
        .unwrap_or_else(|_| "user".to_string());
    let stored_daily: i64 = r.try_get("daily_requests_count").unwrap_or(0);
    let stored_date: String = r.try_get("daily_reset_date").unwrap_or_default();
    let daily_used = if stored_date == today {
        stored_daily.max(0)
    } else {
        0
    };
    let is_unlimited = user_role == "admin";

    Ok(ApiKeyRecord {
        id: r.try_get("id")?,
        user_id: r.try_get("user_id")?,
        username: r.try_get("username")?,
        name: r.try_get("name")?,
        key_value: r.try_get("key_value")?,
        status: r.try_get("status")?,
        requests_count: r.try_get("requests_count")?,
        daily_requests_count: daily_used,
        daily_limit: if is_unlimited {
            None
        } else {
            Some(DAILY_API_KEY_LIMIT)
        },
        daily_remaining: if is_unlimited {
            None
        } else {
            Some((DAILY_API_KEY_LIMIT - daily_used).max(0))
        },
        daily_reset_at: reset_at,
        is_unlimited,
        created_at: r.try_get("created_at")?,
        last_used_at: r.try_get("last_used_at")?,
    })
}

fn map_request_log(r: &SqliteRow) -> Result<RequestLogRecord, sqlx::Error> {
    Ok(RequestLogRecord {
        id: r.try_get("id")?,
        timestamp: r.try_get("timestamp")?,
        method: r.try_get("method")?,
        endpoint: r.try_get("endpoint")?,
        username: r.try_get("username")?,
        status_code: r.try_get("status_code")?,
        duration_ms: r.try_get("duration_ms")?,
        bytes_sent: r.try_get("bytes_sent")?,
    })
}

fn map_endpoint(r: &SqliteRow) -> Result<EndpointRecord, sqlx::Error> {
    let raw_params: String = r.try_get("request_params").unwrap_or_default();
    let raw_headers: String = r.try_get("request_headers").unwrap_or_default();
    let request_params: Vec<EndpointParamDoc> =
        serde_json::from_str(&raw_params).unwrap_or_default();
    let request_headers: Vec<EndpointParamDoc> =
        serde_json::from_str(&raw_headers).unwrap_or_default();

    Ok(EndpointRecord {
        id: r.try_get("id")?,
        method: r.try_get("method")?,
        path: r.try_get("path")?,
        category: r.try_get("category")?,
        summary: r.try_get("summary")?,
        description: r.try_get("description")?,
        auth_required: r.try_get::<i64, _>("auth_required")? != 0,
        status: r.try_get("status")?,
        sample_response: r.try_get("sample_response")?,
        request_params,
        request_headers,
        request_body: r.try_get("request_body").unwrap_or_default(),
        updated_at: r.try_get("updated_at")?,
    })
}

fn canonical_endpoints() -> Vec<SeedEndpoint> {
    vec![
        SeedEndpoint {
            method: "GET",
            path: "/api/stats",
            category: "Health & Stats",
            summary: "Server Health & Full Device Specs",
            description: "Mengembalikan status health API beserta informasi penuh server hosting secara real-time (hostname, platform, arch, CPU, load average, memory, swap, disk root, uptime, versi Rust, serta PID/RSS/uptime proses).",
            auth_required: false,
            sample_response: "{\n  \"status\": true,\n  \"service\": \"highschool-dxd-api\",\n  \"time\": \"<live ISO-8601 UTC>\",\n  \"device\": { \"hostname\": \"...\", \"cpu\": {}, \"memory\": {}, \"swap\": {}, \"disk\": {}, \"process\": {} }\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Authorization","in":"header","type":"string","required":false,"description":"Opsional. Format Bearer <API_KEY> untuk mencatat pemakaian API Key."}]"#,
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/health",
            category: "Health & Stats",
            summary: "Health Check Endpoint",
            description: "Alias langsung dari GET /api/stats untuk monitoring uptime dan health probe.",
            auth_required: false,
            sample_response: "{\n  \"status\": true,\n  \"service\": \"highschool-dxd-api\",\n  \"device\": { \"uptime\": \"...\" }\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Authorization","in":"header","type":"string","required":false,"description":"Opsional. Format Bearer <API_KEY> untuk mencatat pemakaian API Key."}]"#,
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/auth/config",
            category: "Authentication",
            summary: "Status Konfigurasi Auth (OTP & GitHub)",
            description: "Memeriksa apakah verifikasi OTP (SMTP) dan GitHub OAuth sudah dikonfigurasi di src/config.rs.",
            auth_required: false,
            sample_response: "{\n  \"success\": true,\n  \"otp_enabled\": false,\n  \"smtp_configured\": false,\n  \"github_configured\": false\n}",
            request_params: "[]",
            request_headers: "[]",
            request_body: "",
        },
        SeedEndpoint {
            method: "POST",
            path: "/api/auth/register",
            category: "Authentication",
            summary: "Registrasi User Baru",
            description: "Mendaftarkan akun developer baru ke SQLite dengan Argon2 password hashing. OTP otomatis nonaktif jika SMTP belum diatur di src/config.rs.",
            auth_required: false,
            sample_response: "{\n  \"success\": true,\n  \"otp_required\": false,\n  \"user\": { \"username\": \"...\", \"role\": \"user\" }\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Content-Type","in":"header","type":"string","required":true,"description":"Harus application/json."}]"#,
            request_body: "{\n  \"username\": \"developer01\",\n  \"email\": \"developer01@example.com\",\n  \"password\": \"password123\",\n  \"display_name\": \"Developer Satu\"\n}",
        },
        SeedEndpoint {
            method: "POST",
            path: "/api/auth/login",
            category: "Authentication",
            summary: "Login User / Administrator",
            description: "Autentikasi memakai username atau email serta password, menerbitkan cookie sesi HttpOnly.",
            auth_required: false,
            sample_response: "{\n  \"success\": true,\n  \"redirect\": \"/docs\",\n  \"user\": { \"username\": \"...\", \"role\": \"user\" }\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Content-Type","in":"header","type":"string","required":true,"description":"Harus application/json."}]"#,
            request_body: "{\n  \"identifier\": \"admin\",\n  \"password\": \"your-password\",\n  \"remember_me\": true\n}",
        },
        SeedEndpoint {
            method: "POST",
            path: "/api/auth/logout",
            category: "Authentication",
            summary: "Logout Sesi Aktif",
            description: "Menghapus token sesi dari SQLite dan membersihkan cookie sesi.",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"message\": \"Berhasil keluar dari sesi.\"\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Cookie","in":"header","type":"string","required":true,"description":"Cookie sesi dxd_session aktif (dikirim otomatis oleh browser)."}]"#,
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/auth/me",
            category: "Authentication",
            summary: "Profil User & API Key Aktif",
            description: "Mengembalikan data akun yang sedang login beserta daftar API Key miliknya.",
            auth_required: false,
            sample_response: "{\n  \"authenticated\": true,\n  \"user\": { \"username\": \"...\" },\n  \"api_keys\": []\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Cookie","in":"header","type":"string","required":false,"description":"Cookie sesi dxd_session (jika kosong mengembalikan authenticated: false)."}]"#,
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/auth/github",
            category: "Authentication",
            summary: "GitHub OAuth Login",
            description: "Mengalihkan ke GitHub OAuth bila key tersedia di src/config.rs, atau mengembalikan alert konfigurasi bila belum diatur.",
            auth_required: false,
            sample_response: "{\n  \"success\": false,\n  \"configured\": false,\n  \"code\": \"GITHUB_OAUTH_NOT_CONFIGURED\"\n}",
            request_params: "[]",
            request_headers: "[]",
            request_body: "",
        },
        SeedEndpoint {
            method: "POST",
            path: "/api/auth/forgot-password",
            category: "Authentication",
            summary: "Permintaan Reset Password",
            description: "Mengirimkan instruksi reset password ke email pengguna jika SMTP sudah dikonfigurasi.",
            auth_required: false,
            sample_response: "{\n  \"success\": true,\n  \"smtp_configured\": true,\n  \"message\": \"Instruksi reset password telah dijadwalkan.\"\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Content-Type","in":"header","type":"string","required":true,"description":"Harus application/json."}]"#,
            request_body: "{\n  \"email\": \"developer01@example.com\"\n}",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/keys",
            category: "API Keys",
            summary: "Daftar API Key Saya",
            description: "Menampilkan seluruh API Key milik pengguna yang sedang login.",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"data\": [ { \"id\": 1, \"name\": \"...\", \"key_value\": \"dxd_live_...\" } ]\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Cookie","in":"header","type":"string","required":true,"description":"Cookie sesi dxd_session pengguna yang sedang login."}]"#,
            request_body: "",
        },
        SeedEndpoint {
            method: "POST",
            path: "/api/keys",
            category: "API Keys",
            summary: "Buat API Key Baru",
            description: "Membuat token API Key baru secara acak untuk pengguna yang sedang login.",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"data\": { \"name\": \"My App\", \"key_value\": \"dxd_live_...\" }\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Cookie","in":"header","type":"string","required":true,"description":"Cookie sesi dxd_session pengguna yang sedang login."},{"name":"Content-Type","in":"header","type":"string","required":true,"description":"Harus application/json."}]"#,
            request_body: "{\n  \"name\": \"Production App Key\"\n}",
        },
        SeedEndpoint {
            method: "DELETE",
            path: "/api/keys/{id}",
            category: "API Keys",
            summary: "Hapus API Key Saya",
            description: "Menghapus satu API Key berdasarkan ID milik pengguna yang sedang login.",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"message\": \"API Key dihapus.\"\n}",
            request_params: r#"[{"name":"id","in":"path","type":"integer","required":true,"description":"ID numerik API Key milik pengguna yang akan dihapus."}]"#,
            request_headers: r#"[{"name":"Cookie","in":"header","type":"string","required":true,"description":"Cookie sesi dxd_session pengguna yang sedang login."}]"#,
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/profile",
            category: "User Profile",
            summary: "Statistik & Profil Pengguna",
            description: "Mengambil profil pengguna yang sedang login beserta total request, traffic, grafik pemakaian 7 hari, API Key, dan riwayat aktivitas real-time.",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"data\": { \"user\": {}, \"total_requests\": 0, \"total_traffic_human\": \"0 B\", \"api_keys\": [] }\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Cookie","in":"header","type":"string","required":true,"description":"Cookie sesi dxd_session pengguna yang sedang login."}]"#,
            request_body: "",
        },
        SeedEndpoint {
            method: "PATCH",
            path: "/api/profile",
            category: "User Profile",
            summary: "Perbarui Profil Pengguna",
            description: "Memperbarui nama tampilan, email, avatar, atau password akun pengguna yang sedang login.",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"message\": \"Profil berhasil diperbarui.\",\n  \"user\": { \"username\": \"...\" }\n}",
            request_params: "[]",
            request_headers: r#"[{"name":"Cookie","in":"header","type":"string","required":true,"description":"Cookie sesi dxd_session pengguna yang sedang login."},{"name":"Content-Type","in":"header","type":"string","required":true,"description":"Harus application/json."}]"#,
            request_body: "{\n  \"display_name\": \"Nama Baru\",\n  \"email\": \"emailbaru@example.com\",\n  \"avatar_url\": \"/assets/avatar-user.png\",\n  \"current_password\": \"\",\n  \"new_password\": \"\"\n}",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/docs/overview",
            category: "Docs & Changelog",
            summary: "Ringkasan Dokumentasi & Statistik Portal",
            description: "Mengembalikan metadata layanan, uptime proses, daftar endpoint, artikel dokumentasi, dan changelog terpublikasi.",
            auth_required: false,
            sample_response: "{\n  \"success\": true,\n  \"version\": \"v1.0.0\",\n  \"endpoints_count\": 15,\n  \"developers_count\": 1,\n  \"endpoints\": [],\n  \"docs\": [],\n  \"changelogs\": []\n}",
            request_params: "[]",
            request_headers: "[]",
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/docs/endpoints",
            category: "Docs & Changelog",
            summary: "Daftar Katalog Endpoint API",
            description: "Menampilkan seluruh endpoint yang terdaftar pada katalog dokumentasi beserta kontrak parameter, header, dan contoh body.",
            auth_required: false,
            sample_response: "{\n  \"success\": true,\n  \"data\": [ { \"id\": 1, \"method\": \"GET\", \"path\": \"/api/stats\", \"request_params\": [], \"request_headers\": [] } ]\n}",
            request_params: r#"[{"name":"q","in":"query","type":"string","required":false,"description":"Kata kunci pencarian pada path, ringkasan, kategori, atau method HTTP."}]"#,
            request_headers: "[]",
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/docs/endpoints/{id}",
            category: "Docs & Changelog",
            summary: "Detail Satu Endpoint API",
            description: "Mengambil detail lengkap satu endpoint berdasarkan ID, termasuk request_params, request_headers, request_body, dan sample_response.",
            auth_required: false,
            sample_response: "{\n  \"success\": true,\n  \"data\": { \"id\": 1, \"method\": \"GET\", \"path\": \"/api/stats\", \"request_params\": [], \"request_headers\": [], \"request_body\": \"\" }\n}",
            request_params: r#"[{"name":"id","in":"path","type":"integer","required":true,"description":"ID numerik endpoint pada katalog dokumentasi."}]"#,
            request_headers: "[]",
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/changelogs",
            category: "Docs & Changelog",
            summary: "Daftar Changelog Rilis API",
            description: "Mengambil seluruh riwayat perubahan (changelog) berstatus published dari Admin Panel.",
            auth_required: false,
            sample_response: "{\n  \"success\": true,\n  \"data\": [ { \"id\": 1, \"version\": \"v1.0.0\", \"title\": \"Rilis Stabil Pertama\", \"status\": \"published\" } ]\n}",
            request_params: r#"[{"name":"category","in":"query","type":"string","required":false,"description":"Filter kategori (Rilis Utama, Fitur Baru, Peningkatan, Perbaikan, Keamanan, Lainnya)."},{"name":"q","in":"query","type":"string","required":false,"description":"Kata kunci pencarian pada versi, judul, ringkasan, atau isi markdown."}]"#,
            request_headers: "[]",
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/changelogs/{id}",
            category: "Docs & Changelog",
            summary: "Detail Changelog Rilis API",
            description: "Mengambil detail satu changelog berstatus published berdasarkan ID numerik atau string versi (misalnya v1.0.0).",
            auth_required: false,
            sample_response: "{\n  \"success\": true,\n  \"data\": { \"id\": 1, \"version\": \"v1.0.0\", \"title\": \"Rilis Stabil Pertama\", \"status\": \"published\" }\n}",
            request_params: r#"[{"name":"id","in":"path","type":"string","required":true,"description":"ID numerik changelog atau string versi (contoh: 1 atau v1.0.0)."}]"#,
            request_headers: "[]",
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/changelogs/rss",
            category: "Docs & Changelog",
            summary: "Feed RSS Changelog Rilis API",
            description: "Mengembalikan feed RSS 2.0 XML untuk seluruh changelog berstatus published.",
            auth_required: false,
            sample_response: "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<rss version=\"2.0\"><channel>...</channel></rss>",
            request_params: "[]",
            request_headers: "[]",
            request_body: "",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/downloader/douyin",
            category: "Downloader",
            summary: "Douyin & TikTok Video Downloader (Query)",
            description: "Mengambil judul, thumbnail, serta seluruh tautan unduhan video (MP4/HD) dan audio (MP3) dari tautan Douyin atau TikTok melalui parameter query url. Wajib API Key (limit 1000 request/hari, reset 00:00 WIB, tanpa akumulasi; Admin unlimited).",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"data\": {\n    \"title\": \"#修女cos #修女 谁要的返场#微胖\",\n    \"thumbnail\": \"https://...\",\n    \"downloads\": [\n      { \"quality\": \"MP4 [1]\", \"type\": \"video\", \"url\": \"https://...\" },\n      { \"quality\": \"MP4 HD\", \"type\": \"video\", \"url\": \"https://...\" },\n      { \"quality\": \"MP3\", \"type\": \"audio\", \"url\": \"https://...\" }\n    ],\n    \"video\": [\"https://...\"],\n    \"audio\": \"https://...\"\n  },\n  \"timestamp\": \"2026-12-10T00:00:00Z\"\n}",
            request_params: r#"[{"name":"url","in":"query","type":"string","required":true,"description":"URL video Douyin atau TikTok (contoh: https://www.douyin.com/video/7256984651137289483)."},{"name":"apikey","in":"query","type":"string","required":false,"description":"API Key Anda (opsional jika sudah dikirim via header Authorization: Bearer atau x-api-key)."}]"#,
            request_headers: r#"[{"name":"Authorization","in":"header","type":"string","required":false,"description":"Bearer <API_KEY> (wajib salah satu dari Authorization, x-api-key, atau query ?apikey=)."},{"name":"x-api-key","in":"header","type":"string","required":false,"description":"API Key langsung pada header (alternatif dari Authorization Bearer atau ?apikey=)."}]"#,
            request_body: "",
        },
        SeedEndpoint {
            method: "POST",
            path: "/api/downloader/douyin",
            category: "Downloader",
            summary: "Douyin & TikTok Video Downloader (JSON Body)",
            description: "Mengambil judul, thumbnail, dan tautan unduhan video/audio Douyin atau TikTok melalui request body JSON. Wajib API Key (limit 1000 request/hari, reset 00:00 WIB, tanpa akumulasi; Admin unlimited).",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"data\": {\n    \"title\": \"#修女cos #修女 谁要的返场#微胖\",\n    \"thumbnail\": \"https://...\",\n    \"downloads\": [\n      { \"quality\": \"MP4 [1]\", \"type\": \"video\", \"url\": \"https://...\" },\n      { \"quality\": \"MP4 HD\", \"type\": \"video\", \"url\": \"https://...\" },\n      { \"quality\": \"MP3\", \"type\": \"audio\", \"url\": \"https://...\" }\n    ],\n    \"video\": [\"https://...\"],\n    \"audio\": \"https://...\"\n  },\n  \"timestamp\": \"2026-12-10T00:00:00Z\"\n}",
            request_params: r#"[{"name":"apikey","in":"query","type":"string","required":false,"description":"API Key Anda (opsional jika sudah dikirim via header Authorization: Bearer atau x-api-key)."}]"#,
            request_headers: r#"[{"name":"Authorization","in":"header","type":"string","required":false,"description":"Bearer <API_KEY> (wajib salah satu dari Authorization, x-api-key, atau query ?apikey=)."},{"name":"x-api-key","in":"header","type":"string","required":false,"description":"API Key langsung pada header (alternatif dari Authorization Bearer atau ?apikey=)."},{"name":"Content-Type","in":"header","type":"string","required":true,"description":"Harus bernilai application/json."}]"#,
            request_body: "{\n  \"url\": \"https://www.douyin.com/video/7256984651137289483\"\n}",
        },
        SeedEndpoint {
            method: "GET",
            path: "/api/downloader/tiktok",
            category: "Downloader",
            summary: "TikTok Video & Audio Downloader (Query)",
            description: "Mengambil judul, thumbnail, serta tautan unduhan langsung video (MP4/HD) dan audio (MP3) TikTok melalui parameter query url. Wajib API Key (limit 1000 request/hari, reset 00:00 WIB, tanpa akumulasi; Admin unlimited).",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"data\": {\n    \"title\": \"oh no desu wa 😰#fyp\",\n    \"thumbnail\": \"https://...\",\n    \"downloads\": [\n      { \"quality\": \"MP4 [1]\", \"type\": \"video\", \"url\": \"https://...\" },\n      { \"quality\": \"MP4 HD\", \"type\": \"video\", \"url\": \"https://...\" },\n      { \"quality\": \"MP3\", \"type\": \"audio\", \"url\": \"https://...\" }\n    ],\n    \"video\": [\"https://...\"],\n    \"audio\": \"https://...\"\n  },\n  \"timestamp\": \"2026-12-10T00:00:00Z\"\n}",
            request_params: r#"[{"name":"url","in":"query","type":"string","required":true,"description":"URL postingan video TikTok (contoh: https://www.tiktok.com/@nemuririi/video/7377496474835291410)."},{"name":"apikey","in":"query","type":"string","required":false,"description":"API Key Anda (opsional jika sudah dikirim via header Authorization: Bearer atau x-api-key)."}]"#,
            request_headers: r#"[{"name":"Authorization","in":"header","type":"string","required":false,"description":"Bearer <API_KEY> (wajib salah satu dari Authorization, x-api-key, atau query ?apikey=)."},{"name":"x-api-key","in":"header","type":"string","required":false,"description":"API Key langsung pada header (alternatif dari Authorization Bearer atau ?apikey=)."}]"#,
            request_body: "",
        },
        SeedEndpoint {
            method: "POST",
            path: "/api/downloader/tiktok",
            category: "Downloader",
            summary: "TikTok Video & Audio Downloader (JSON Body)",
            description: "Mengambil judul, thumbnail, serta tautan unduhan langsung video (MP4/HD) dan audio (MP3) TikTok melalui request body JSON. Wajib API Key (limit 1000 request/hari, reset 00:00 WIB, tanpa akumulasi; Admin unlimited).",
            auth_required: true,
            sample_response: "{\n  \"success\": true,\n  \"data\": {\n    \"title\": \"oh no desu wa 😰#fyp\",\n    \"thumbnail\": \"https://...\",\n    \"downloads\": [\n      { \"quality\": \"MP4 [1]\", \"type\": \"video\", \"url\": \"https://...\" },\n      { \"quality\": \"MP4 HD\", \"type\": \"video\", \"url\": \"https://...\" },\n      { \"quality\": \"MP3\", \"type\": \"audio\", \"url\": \"https://...\" }\n    ],\n    \"video\": [\"https://...\"],\n    \"audio\": \"https://...\"\n  },\n  \"timestamp\": \"2026-12-10T00:00:00Z\"\n}",
            request_params: r#"[{"name":"apikey","in":"query","type":"string","required":false,"description":"API Key Anda (opsional jika sudah dikirim via header Authorization: Bearer atau x-api-key)."}]"#,
            request_headers: r#"[{"name":"Authorization","in":"header","type":"string","required":false,"description":"Bearer <API_KEY> (wajib salah satu dari Authorization, x-api-key, atau query ?apikey=)."},{"name":"x-api-key","in":"header","type":"string","required":false,"description":"API Key langsung pada header (alternatif dari Authorization Bearer atau ?apikey=)."},{"name":"Content-Type","in":"header","type":"string","required":true,"description":"Harus bernilai application/json."}]"#,
            request_body: "{\n  \"url\": \"https://www.tiktok.com/@nemuririi/video/7377496474835291410\"\n}",
        },
    ]
}

async fn hash_password_async(password: String) -> Result<String, String> {
    tokio::task::spawn_blocking(move || hash_password(&password))
        .await
        .map_err(|e| format!("Gagal memproses hashing password: {e}"))?
}

pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| format!("Gagal hashing password: {e}"))
}

pub fn verify_password(password: &str, hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

fn generate_session_token() -> String {
    let bytes: [u8; 32] = rand::thread_rng().r#gen();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn generate_api_key() -> String {
    let bytes: [u8; 16] = rand::thread_rng().r#gen();
    let hex: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    format!("dxd_live_{hex}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonical_endpoints_have_valid_json_contracts() {
        for ep in canonical_endpoints() {
            let params: Vec<EndpointParamDoc> = serde_json::from_str(ep.request_params)
                .unwrap_or_else(|e| {
                    panic!("Invalid request_params on {} {}: {e}", ep.method, ep.path)
                });
            let headers: Vec<EndpointParamDoc> = serde_json::from_str(ep.request_headers)
                .unwrap_or_else(|e| {
                    panic!("Invalid request_headers on {} {}: {e}", ep.method, ep.path)
                });
            for p in params {
                assert!(matches!(p.location.as_str(), "query" | "path" | "header"));
            }
            for h in headers {
                assert_eq!(h.location, "header");
            }
            if !ep.request_body.trim().is_empty() {
                let _: Value = serde_json::from_str(ep.request_body).unwrap_or_else(|e| {
                    panic!(
                        "Invalid request_body JSON on {} {}: {e}",
                        ep.method, ep.path
                    )
                });
            }
        }
    }
}
