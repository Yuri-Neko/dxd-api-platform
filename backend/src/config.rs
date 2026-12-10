use serde::Serialize;
use std::path::PathBuf;

/// Returns the workspace project root (`<CARGO_MANIFEST_DIR>/..`).
pub fn project_root() -> PathBuf {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest.parent().map(PathBuf::from).unwrap_or(manifest)
}

fn parse_bool_flag(raw: &str) -> Option<bool> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Some(true),
        "false" | "0" | "no" | "off" => Some(false),
        _ => None,
    }
}

/// Konfigurasi SMTP untuk pengiriman kode OTP & reset password.
/// Jika nilai-nilai di bawah kosong (default), maka verifikasi OTP OTOMATIS NONAKTIF.
#[derive(Debug, Clone, Serialize)]
pub struct SmtpConfig {
    pub host: String,
    pub port: u16,
    pub username: String,
    #[serde(skip_serializing)]
    pub password: String,
    pub from_email: String,
}

impl SmtpConfig {
    pub fn from_env() -> Self {
        Self {
            // Bisa diisi langsung di sini atau melalui file .env
            host: std::env::var("SMTP_HOST")
                .unwrap_or_default()
                .trim()
                .to_string(),
            port: std::env::var("SMTP_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(587),
            username: std::env::var("SMTP_USERNAME")
                .unwrap_or_default()
                .trim()
                .to_string(),
            password: std::env::var("SMTP_PASSWORD")
                .unwrap_or_default()
                .trim()
                .to_string(),
            from_email: std::env::var("SMTP_FROM")
                .unwrap_or_default()
                .trim()
                .to_string(),
        }
    }

    /// True hanya jika seluruh credential SMTP sudah diatur.
    pub fn is_configured(&self) -> bool {
        !self.host.is_empty()
            && !self.username.is_empty()
            && !self.password.is_empty()
            && !self.from_email.is_empty()
    }
}

/// Konfigurasi GitHub OAuth untuk tombol "Login dengan GitHub".
/// Jika `client_id` atau `client_secret` belum diatur, tombol GitHub akan menampilkan alert.
#[derive(Debug, Clone, Serialize)]
pub struct GithubOAuthConfig {
    pub client_id: String,
    #[serde(skip_serializing)]
    pub client_secret: String,
    pub redirect_uri: String,
}

impl GithubOAuthConfig {
    pub fn from_env(port: u16) -> Self {
        Self {
            // Bisa diisi langsung di sini atau melalui file .env
            client_id: std::env::var("GITHUB_CLIENT_ID")
                .unwrap_or_default()
                .trim()
                .to_string(),
            client_secret: std::env::var("GITHUB_CLIENT_SECRET")
                .unwrap_or_default()
                .trim()
                .to_string(),
            redirect_uri: std::env::var("GITHUB_REDIRECT_URI")
                .ok()
                .filter(|v| !v.trim().is_empty())
                .unwrap_or_else(|| format!("http://localhost:{port}/api/auth/github/callback")),
        }
    }

    /// True hanya jika GITHUB_CLIENT_ID dan GITHUB_CLIENT_SECRET sudah diisi.
    pub fn is_configured(&self) -> bool {
        !self.client_id.is_empty() && !self.client_secret.is_empty()
    }
}

/// Konfigurasi utama aplikasi High School DxD Web API.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub app_env: String,
    pub cookie_secure: bool,
    pub cors_allowed_origins: Vec<String>,
    pub service_name: String,
    pub runner_name: Option<String>,
    pub database_path: String,
    pub frontend_dist: String,
    pub default_admin_username: String,
    pub default_admin_email: String,
    pub default_admin_password: String,
    pub smtp: SmtpConfig,
    pub github: GithubOAuthConfig,
}

impl AppConfig {
    pub fn load() -> Self {
        let port = std::env::var("PORT")
            .ok()
            .and_then(|p| p.parse().ok())
            .unwrap_or(19133);

        let app_env = std::env::var("APP_ENV")
            .ok()
            .map(|v| v.trim().to_ascii_lowercase())
            .filter(|v| v == "development" || v == "production")
            .unwrap_or_else(|| "development".to_string());

        let cookie_secure = std::env::var("COOKIE_SECURE")
            .ok()
            .and_then(|v| parse_bool_flag(&v))
            .unwrap_or_else(|| app_env == "production");

        let cors_allowed_origins = std::env::var("CORS_ALLOWED_ORIGINS")
            .ok()
            .map(|raw| {
                raw.split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect::<Vec<_>>()
            })
            .filter(|list| !list.is_empty())
            .unwrap_or_else(|| {
                vec![
                    "http://localhost:5173".to_string(),
                    "http://127.0.0.1:5173".to_string(),
                ]
            });

        let root = project_root();
        let default_db_path = root.join("data").join("dxd_api.db");
        let default_frontend_dist = root.join("frontend").join("build");

        let database_path = std::env::var("DATABASE_PATH")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| default_db_path.to_string_lossy().to_string());

        let frontend_dist = std::env::var("FRONTEND_DIST")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
            .unwrap_or_else(|| default_frontend_dist.to_string_lossy().to_string());

        Self {
            host: std::env::var("HOST").unwrap_or_else(|_| "0.0.0.0".to_string()),
            port,
            app_env,
            cookie_secure,
            cors_allowed_origins,
            service_name: std::env::var("SERVICE_NAME")
                .unwrap_or_else(|_| "highschool-dxd-api".to_string()),
            runner_name: std::env::var("RUNNER_NAME")
                .ok()
                .filter(|s| !s.trim().is_empty()),
            database_path,
            frontend_dist,
            default_admin_username: std::env::var("ADMIN_USERNAME")
                .unwrap_or_else(|_| "admin".to_string()),
            default_admin_email: std::env::var("ADMIN_EMAIL")
                .unwrap_or_else(|_| "admin@dxd.docs".to_string()),
            default_admin_password: std::env::var("ADMIN_PASSWORD")
                .unwrap_or_else(|_| "admin123".to_string()),
            smtp: SmtpConfig::from_env(),
            github: GithubOAuthConfig::from_env(port),
        }
    }

    /// Verifikasi OTP aktif HANYA jika SMTP sudah dikonfigurasi di config.rs / .env.
    pub fn otp_enabled(&self) -> bool {
        self.smtp.is_configured()
    }

    /// Fallback static images directory (`<project_root>/frontend/static/images`)
    /// used when `FRONTEND_DIST/images` has not been built yet.
    pub fn frontend_static_images_dir(&self) -> PathBuf {
        project_root()
            .join("frontend")
            .join("static")
            .join("images")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smtp_and_github_disabled_when_empty() {
        let smtp = SmtpConfig {
            host: String::new(),
            port: 587,
            username: String::new(),
            password: String::new(),
            from_email: String::new(),
        };
        assert!(!smtp.is_configured());

        let gh = GithubOAuthConfig {
            client_id: String::new(),
            client_secret: String::new(),
            redirect_uri: "http://localhost:19133/api/auth/github/callback".into(),
        };
        assert!(!gh.is_configured());
    }

    #[test]
    fn parses_bool_flags_cleanly() {
        assert_eq!(parse_bool_flag("true"), Some(true));
        assert_eq!(parse_bool_flag("1"), Some(true));
        assert_eq!(parse_bool_flag("false"), Some(false));
        assert_eq!(parse_bool_flag("0"), Some(false));
        assert_eq!(parse_bool_flag("invalid"), None);
    }
}
