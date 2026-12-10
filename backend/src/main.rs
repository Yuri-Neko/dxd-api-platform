use api_rust_stats::{AppState, build_app, config::AppConfig, db::Database};
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Instant;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

#[tokio::main]
async fn main() {
    dotenvy::dotenv().ok();

    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "api_rust_stats=info,tower_http=info".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let config = AppConfig::load();
    let db = Database::open(&config)
        .await
        .expect("Failed to initialize SQLite database");

    tracing::info!(
        "Env: {} | Cookie Secure: {} | DB: {} | Frontend Dist: {}",
        config.app_env,
        config.cookie_secure,
        config.database_path,
        config.frontend_dist
    );

    tracing::info!(
        "OTP Verification: {} | GitHub OAuth: {}",
        if config.otp_enabled() {
            "ENABLED (SMTP configured)"
        } else {
            "DISABLED (SMTP belum diatur di src/config.rs)"
        },
        if config.github.is_configured() {
            "ENABLED"
        } else {
            "DISABLED (Key belum diatur di src/config.rs)"
        }
    );

    let addr: SocketAddr = format!("{}:{}", config.host, config.port)
        .parse()
        .expect("Invalid HOST:PORT configuration");

    let state = Arc::new(AppState {
        config,
        db,
        started_at: Instant::now(),
    });

    let app = build_app(state);

    tracing::info!("High School DxD Web API listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("Failed to bind TCP listener");

    axum::serve(listener, app)
        .await
        .expect("Server failed unexpectedly");
}
