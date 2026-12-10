use serde::{Deserialize, Serialize};

// ── Health / Device Stats Models (GET /api/stats & /health) ──

#[derive(Debug, Serialize)]
pub struct StatsResponse {
    pub status: bool,
    pub service: String,
    pub time: String,
    pub device: DeviceInfo,
}

#[derive(Debug, Serialize)]
pub struct DeviceInfo {
    pub hostname: String,
    pub platform: String,
    pub arch: String,
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub swap: SwapInfo,
    pub disk: DiskInfo,
    pub uptime: String,
    pub uptime_sec: u64,
    pub rust: String,
    pub process: ProcessInfo,
    pub runner: String,
}

#[derive(Debug, Serialize)]
pub struct CpuInfo {
    pub model: String,
    pub cores: usize,
    pub speed_mhz: u64,
    pub load_avg: [f64; 3],
    pub load_avg_readable: String,
}

#[derive(Debug, Serialize)]
pub struct MemoryInfo {
    pub total: String,
    pub used: String,
    pub available: String,
    pub total_bytes: u64,
    pub used_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct SwapInfo {
    pub total: String,
    pub used: String,
    pub total_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct DiskInfo {
    pub total: String,
    pub free: String,
    pub used: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub rss: String,
    pub uptime: String,
    pub rss_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct HardwareUsage {
    pub cpu_percent: u8,
    pub ram_percent: u8,
    pub disk_percent: u8,
}

// ── Auth & User Models ──

#[derive(Debug, Clone, Serialize)]
pub struct UserPublic {
    pub id: i64,
    pub username: String,
    pub display_name: String,
    pub email: String,
    pub role: String,
    pub status: String,
    pub otp_verified: bool,
    pub avatar_url: String,
    pub created_at: String,
    pub last_login: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct RegisterPayload {
    pub username: String,
    pub email: String,
    pub password: String,
    pub display_name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct LoginPayload {
    pub identifier: String,
    pub password: String,
    #[serde(default)]
    pub remember_me: bool,
}

#[derive(Debug, Deserialize)]
pub struct ForgotPasswordPayload {
    pub email: String,
}

// ── API Keys ──

#[derive(Debug, Clone, Serialize)]
pub struct ApiKeyRecord {
    pub id: i64,
    pub user_id: i64,
    pub username: String,
    pub name: String,
    pub key_value: String,
    pub status: String,
    pub requests_count: i64,
    pub daily_requests_count: i64,
    pub daily_limit: Option<i64>,
    pub daily_remaining: Option<i64>,
    pub daily_reset_at: String,
    pub is_unlimited: bool,
    pub created_at: String,
    pub last_used_at: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct CreateApiKeyPayload {
    pub name: String,
}

// ── API Endpoints Catalog ──

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct EndpointParamDoc {
    pub name: String,
    #[serde(rename = "in")]
    pub location: String,
    #[serde(rename = "type")]
    pub param_type: String,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub description: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct EndpointRecord {
    pub id: i64,
    pub method: String,
    pub path: String,
    pub category: String,
    pub summary: String,
    pub description: String,
    pub auth_required: bool,
    pub status: String,
    pub sample_response: String,
    pub request_params: Vec<EndpointParamDoc>,
    pub request_headers: Vec<EndpointParamDoc>,
    pub request_body: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct EndpointPayload {
    pub method: String,
    pub path: String,
    pub category: String,
    pub summary: String,
    pub description: String,
    #[serde(default)]
    pub auth_required: bool,
    #[serde(default = "default_active")]
    pub status: String,
    #[serde(default = "default_sample_json")]
    pub sample_response: String,
    #[serde(default)]
    pub request_params: Vec<EndpointParamDoc>,
    #[serde(default)]
    pub request_headers: Vec<EndpointParamDoc>,
    #[serde(default)]
    pub request_body: String,
}

fn default_active() -> String {
    "active".to_string()
}

fn default_sample_json() -> String {
    "{\n  \"success\": true,\n  \"data\": {}\n}".to_string()
}

// ── Logs & Admin Activities ──

#[derive(Debug, Clone, Serialize)]
pub struct RequestLogRecord {
    pub id: i64,
    pub timestamp: String,
    pub method: String,
    pub endpoint: String,
    pub username: String,
    pub status_code: i64,
    pub duration_ms: i64,
    pub bytes_sent: i64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdminActivityRecord {
    pub id: i64,
    pub actor: String,
    pub action: String,
    pub icon_type: String,
    pub created_at: String,
}

// ── Docs Content ──

#[derive(Debug, Clone, Serialize)]
pub struct DocArticleRecord {
    pub id: i64,
    pub slug: String,
    pub title: String,
    pub category: String,
    pub content: String,
    pub version: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct DocArticlePayload {
    pub slug: String,
    pub title: String,
    pub category: String,
    pub content: String,
    #[serde(default = "default_version")]
    pub version: String,
}

fn default_version() -> String {
    "v1.0.0".to_string()
}

// ── Admin User Management ──

#[derive(Debug, Deserialize)]
pub struct AdminCreateUserPayload {
    pub username: String,
    pub email: String,
    pub password: String,
    pub display_name: Option<String>,
    #[serde(default = "default_role_user")]
    pub role: String,
}

fn default_role_user() -> String {
    "user".to_string()
}

#[derive(Debug, Deserialize)]
pub struct AdminUpdateUserPayload {
    pub role: Option<String>,
    pub status: Option<String>,
    pub display_name: Option<String>,
}

// ── Admin Overview Payload ──

#[derive(Debug, Serialize)]
pub struct DailyRequestPoint {
    pub label: String,
    pub full_date: String,
    pub count: i64,
}

#[derive(Debug, Serialize)]
pub struct StatusBreakdown {
    pub total: i64,
    pub ok_2xx: i64,
    pub bad_400: i64,
    pub unauth_401: i64,
    pub err_500: i64,
    pub ok_pct: f64,
    pub bad_pct: f64,
    pub unauth_pct: f64,
    pub err_pct: f64,
}

#[derive(Debug, Serialize)]
pub struct AdminOverview {
    pub total_users: i64,
    pub total_endpoints: i64,
    pub active_api_keys: i64,
    pub total_traffic_human: String,
    pub total_traffic_bytes: u64,
    pub daily_requests: Vec<DailyRequestPoint>,
    pub status_breakdown: StatusBreakdown,
    pub server_usage: HardwareUsage,
    pub recent_requests: Vec<RequestLogRecord>,
    pub admin_activities: Vec<AdminActivityRecord>,
}

// ── Changelogs ──

#[derive(Debug, Clone, Serialize)]
pub struct ChangelogRecord {
    pub id: i64,
    pub version: String,
    pub title: String,
    pub category: String,
    pub release_date: String,
    pub summary: String,
    pub content_markdown: String,
    pub cover_image: String,
    pub status: String,
    pub created_by: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct ChangelogPayload {
    pub version: String,
    pub title: String,
    pub category: String,
    pub release_date: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub content_markdown: String,
    #[serde(default = "default_cover_image")]
    pub cover_image: String,
    #[serde(default = "default_published")]
    pub status: String,
}

fn default_cover_image() -> String {
    "/assets/cover-rias.png".to_string()
}

fn default_published() -> String {
    "published".to_string()
}

// ── User Profile ──

#[derive(Debug, Deserialize)]
pub struct UpdateProfilePayload {
    pub display_name: Option<String>,
    pub email: Option<String>,
    pub current_password: Option<String>,
    pub new_password: Option<String>,
    pub avatar_url: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct ProfileStatsResponse {
    pub user: UserPublic,
    pub total_requests: i64,
    pub total_traffic_human: String,
    pub total_traffic_bytes: u64,
    pub server_uptime: String,
    pub api_keys_count: usize,
    pub daily_requests: Vec<DailyRequestPoint>,
    pub recent_activities: Vec<RequestLogRecord>,
    pub api_keys: Vec<ApiKeyRecord>,
}
