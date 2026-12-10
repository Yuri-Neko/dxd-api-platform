# DXD API Platform — Backend API & Architecture Notes

Reference contract for the Rust (Axum 0.8 + SQLx 0.8 async SQLite) backend at `backend/`.

---

## 1. Runtime & Environment Configuration

| Variable | Default | Notes |
|---|---|---|
| `HOST` | `0.0.0.0` | Bind address |
| `PORT` | `19133` | HTTP listen port |
| `APP_ENV` | `development` | `development` \| `production` |
| `COOKIE_SECURE` | `true` if `APP_ENV=production`, else `false` | Adds `; Secure` to `dxd_session` cookie |
| `CORS_ALLOWED_ORIGINS` | `http://localhost:5173,http://127.0.0.1:5173` | Comma-separated explicit origins; credentials enabled (`allow_credentials(true)`) |
| `DATABASE_PATH` | `<project_root>/data/dxd_api.db` (resolved via `CARGO_MANIFEST_DIR/..`) | Relative env values resolve against CWD |
| `FRONTEND_DIST` | `<project_root>/frontend/build` | SvelteKit `adapter-static` output directory containing `200.html` |
| `SERVICE_NAME` | `highschool-dxd-api` | Returned in `/api/stats`, `/health`, `/api/docs/overview`, `/api/auth/config` |
| `RUNNER_NAME` | OS hostname | Optional override for `device.runner` in `/api/stats` |
| `ADMIN_USERNAME` / `ADMIN_EMAIL` / `ADMIN_PASSWORD` | `admin` / `admin@dxd.docs` / `admin123` | Used only when seeding initial admin (when zero `role = 'admin'` users exist) |
| `SMTP_*` / `GITHUB_*` | empty | Optional; OTP and GitHub OAuth stay disabled when unset |

### Cookies & CORS
- Session cookie name: `dxd_session`
- Cookie flags: `Path=/; HttpOnly; SameSite=Lax; Max-Age=<86400 | 2592000>` (`+ ; Secure` when `COOKIE_SECURE=true`).
- Frontend `fetch` calls from Vite dev (`5173`) or same origin (`19133`) should send `credentials: 'include'` (or `'same-origin'`).
- CORS explicitly allows methods `GET, POST, PUT, PATCH, DELETE, OPTIONS` and headers `Content-Type, Authorization, Accept` with `Access-Control-Allow-Credentials: true`.

---

## 2. Static Assets & Server-Side Page Guards

Axum serves the SvelteKit SPA (`200.html` fallback) and static assets:

- `/_app/*` → `FRONTEND_DIST/_app`
- `/images/*` → `FRONTEND_DIST/images` (falls back to `<project_root>/frontend/static/images`)
- `/assets/*` → `FRONTEND_DIST/images` (falls back to `<project_root>/frontend/static/images`) — preserves DB records referencing `/assets/*.png`
- Root static files (e.g., `/favicon.png`, `/robots.txt`) → served from `FRONTEND_DIST` if present.

### Authoritative Page Route Guards

All valid guarded pages serve `FRONTEND_DIST/200.html` with HTTP `200 OK` (or HTTP `503 Service Unavailable` plain text `"Frontend belum di-build: jalankan pnpm build di frontend/"` if `200.html` does not exist yet).

| Route(s) | Guard | Redirect on Fail (HTTP `303 See Other`) |
|---|---|---|
| `/`, `/endpoints`, `/endpoints/{slug}`, `/changelogs`, `/changelogs/{slug}` | Public | — |
| `/login`, `/register` | Guest only | Logged-in → `/docs` |
| `/docs`, `/profile`, `/playground` | Logged-in user | Guest → `/login?next=<path>` |
| `/admin`, `/admin/users`, `/admin/endpoints`, `/admin/keys`, `/admin/changelogs`, `/admin/docs`, `/admin/logs`, `/admin/settings`, `/admin/monitoring`, `/admin/backup` | Admin (`role == "admin"`) | Guest → `/login?next=<path>`; Non-admin → `/docs?error=admin_only` |

### Fallback Behavior
- Unknown `/api` or `/api/*` → HTTP `404 Not Found` JSON: `{ "success": false, "message": "Endpoint tidak ditemukan" }`.
- Unknown non-API path → HTTP `404 Not Found` with `FRONTEND_DIST/200.html` body (so SvelteKit renders its 404 UI with a real 404 status).

---

## 3. Data Shapes (New & Updated Schemas)

### `EndpointParamDoc`
```ts
export interface EndpointParamDoc {
  name: string;
  in: 'query' | 'path' | 'header';
  type: string;
  required: boolean;
  description: string;
}
```

### `EndpointRecord`
Returned by `GET /api/docs/endpoints`, `GET /api/docs/endpoints/{id}`, `GET /api/docs/overview` (`.endpoints`), `GET|POST /api/admin/endpoints`, and `GET /api/admin/backup` (`.endpoints`):
```ts
export interface EndpointRecord {
  id: number;
  method: string;
  path: string;
  category: string;
  summary: string;
  description: string;
  auth_required: boolean;
  status: 'active' | 'deprecated' | 'maintenance';
  sample_response: string;
  request_params: EndpointParamDoc[];   // JSON array (never an escaped string)
  request_headers: EndpointParamDoc[];  // JSON array (never an escaped string)
  request_body: string;                 // Example JSON string (empty string if no body)
  updated_at: string;                   // RFC 3339 timestamp
}
```

### `EndpointPayload` (Request body for `POST /api/admin/endpoints` & `PUT /api/admin/endpoints/{id}`)
```ts
export interface EndpointPayload {
  method: string;
  path: string;                         // Must start with "/"
  category: string;
  summary: string;
  description: string;
  auth_required?: boolean;              // default: false
  status?: 'active' | 'deprecated' | 'maintenance'; // default: "active"
  sample_response?: string;             // default: "{\n  \"success\": true,\n  \"data\": {}\n}"
  request_params?: EndpointParamDoc[];  // default: []
  request_headers?: EndpointParamDoc[]; // default: []
  request_body?: string;                // default: ""
}
```

### `ChangelogRecord`
Returned by `GET /api/changelogs`, `GET /api/changelogs/{slug}`, `GET /api/docs/overview` (`.changelogs`), `GET|POST /api/admin/changelogs`, `GET /api/admin/changelogs/{id}`, and `GET /api/admin/backup` (`.changelogs`):
```ts
export interface ChangelogRecord {
  id: number;
  version: string;
  title: string;
  category: 'Rilis Utama' | 'Fitur Baru' | 'Peningkatan' | 'Perbaikan' | 'Keamanan' | 'Lainnya' | string;
  release_date: string;                 // YYYY-MM-DD
  summary: string;
  content_markdown: string;
  cover_image: string;                  // e.g. "/assets/cover-rias.png"
  status: 'published' | 'draft';
  created_by: string;
  created_at: string;
  updated_at: string;
}
```

### `ChangelogPayload` (Request body for `POST /api/admin/changelogs` & `PUT /api/admin/changelogs/{id}`)
```ts
export interface ChangelogPayload {
  version: string;                      // required
  title: string;                        // required
  category: string;                     // default: "Rilis Utama" if empty
  release_date: string;                 // YYYY-MM-DD (defaults to today UTC on create if empty)
  summary?: string;                     // default: ""
  content_markdown?: string;            // default: ""
  cover_image?: string;                 // default: "/assets/cover-rias.png"
  status?: 'published' | 'draft';       // default: "published"
}
```

---

## 4. Complete API Reference

Auth legend:
- **Public**: No cookie required.
- **User**: Valid `dxd_session` cookie (`401` JSON if missing/expired).
- **Admin**: Valid `dxd_session` cookie with `role === "admin"` (`401` if unauthenticated, `403` if non-admin).

### 4.1 Health & System Stats (`routes/other/health.rs`)

| Method | Path | Auth | Query / Body | Exact Response Shape |
|---|---|---|---|---|
| `GET` | `/health` | Public | Optional header `Authorization: Bearer <API_KEY>` (logged) | `200` `StatsResponse`: `{ status: true, service, time, device: { hostname, platform, arch, cpu: { model, cores, speed_mhz, load_avg: [f64; 3], load_avg_readable }, memory: { total, used, available, total_bytes, used_bytes }, swap: { total, used, total_bytes }, disk: { total, free, used, total_bytes, free_bytes }, uptime, uptime_sec, rust, process: { pid, rss, uptime, rss_bytes }, runner } }` |
| `GET` | `/api/stats` | Public | Optional header `Authorization: Bearer <API_KEY>` (logged) | Exact same `StatsResponse` as `/health` (Indonesian uptime formatting) |

### 4.2 Authentication (`routes/auth/mod.rs` & `auth.rs`)

| Method | Path | Auth | Query / Body | Exact Response Shape |
|---|---|---|---|---|
| `GET` | `/api/auth/config` | Public | — | `200` `{ success: true, service_name, otp_enabled, smtp_configured, github_configured }` |
| `POST` | `/api/auth/register` | Public | Body: `{ username, email, password, display_name? }` | `201` (+ `Set-Cookie: dxd_session=...`): `{ success: true, otp_required, message, user: UserPublic }`<br>`400`: `{ success: false, message }` |
| `POST` | `/api/auth/login` | Public | Body: `{ identifier, password, remember_me? }` | `200` (+ `Set-Cookie: dxd_session=...`): `{ success: true, message, redirect: "/admin" \| "/docs", user: UserPublic }`<br>`401`: `{ success: false, message }` |
| `POST` | `/api/auth/logout` | Public/User | — | `200` (+ clears `dxd_session` cookie): `{ success: true, message: "Berhasil keluar dari sesi." }` |
| `GET` | `/api/auth/me` | Public | — | `200` Logged in: `{ authenticated: true, user: UserPublic, api_keys: ApiKeyRecord[] }`<br>`200` Guest: `{ authenticated: false, user: null, api_keys: [] }` |
| `GET` | `/api/auth/github` | Public | — | `200` (if configured): `{ success: true, configured: true, authorize_url }`<br>`400` (if unconfigured): `{ success: false, configured: false, code: "GITHUB_OAUTH_NOT_CONFIGURED", message }` |
| `POST` | `/api/auth/forgot-password` | Public | Body: `{ email }` | `200` (if SMTP configured): `{ success: true, smtp_configured: true, message }`<br>`400`: `{ success: false, smtp_configured?: false, message }` |

### 4.3 User Profile & Personal API Keys (`routes/user/`)

| Method | Path | Auth | Query / Body | Exact Response Shape |
|---|---|---|---|---|
| `GET` | `/api/profile` | User | — | `200` `{ success: true, data: ProfileStatsResponse }` where `ProfileStatsResponse = { user, total_requests, total_traffic_human, total_traffic_bytes, server_uptime, api_keys_count, daily_requests: DailyRequestPoint[], recent_activities: RequestLogRecord[], api_keys: ApiKeyRecord[] }` |
| `PATCH` | `/api/profile` | User | Body: `{ display_name?, email?, avatar_url?, current_password?, new_password? }` (`avatar_url` accepts `/assets/*` or `/images/*`) | `200` `{ success: true, message: "Profil berhasil diperbarui.", user: UserPublic }`<br>`400` `{ success: false, message }` |
| `GET` | `/api/keys` | User | — | `200` `{ success: true, data: ApiKeyRecord[] }` |
| `POST` | `/api/keys` | User | Body: `{ name }` | `201` `{ success: true, data: ApiKeyRecord }`<br>`400` `{ success: false, message }` |
| `DELETE` | `/api/keys/{id}` | User | Path: `id` (integer) | `200` `{ success: true, message: "API Key dihapus." }`<br>`404` `{ success: false, message }` |

### 4.4 Documentation & Public Changelogs (`routes/docs/`)

| Method | Path | Auth | Query / Body | Exact Response Shape |
|---|---|---|---|---|
| `GET` | `/api/docs/overview` | Public | — | `200` `{ success: true, version, service, uptime_sec, uptime_human, endpoints_count, developers_count, endpoints: EndpointRecord[], docs: DocArticleRecord[], changelogs: ChangelogRecord[] }` (`changelogs` includes only `status = 'published'`) |
| `GET` | `/api/docs/endpoints` | Public | Query: `?q=<search>` | `200` `{ success: true, data: EndpointRecord[] }` |
| `GET` | `/api/docs/endpoints/{id}` | Public | Path: `id` (integer) | `200` `{ success: true, data: EndpointRecord }`<br>`404` `{ success: false, message: "Endpoint tidak ditemukan." }` |
| `GET` | `/api/changelogs` | Public | Query: `?category=<cat>&q=<search>` | `200` `{ success: true, data: ChangelogRecord[] }` (only `status = 'published'`) |
| `GET` | `/api/changelogs/{slug}` | Public | Path: `slug` (integer `id` OR version string e.g. `v1.0.0`) | `200` `{ success: true, data: ChangelogRecord }` (only if `status = 'published'`)<br>`404` `{ success: false, message: "Changelog tidak ditemukan." }` |
| `GET` | `/api/changelogs/rss` | Public | — | `200` `application/rss+xml; charset=utf-8` XML feed (only `status = 'published'`) |

### 4.4b Downloader (`routes/downloader/{douyin,tiktok}.rs` & `lib/{douyin,tiktok}.rs`)

> **Wajib API Key + Kuota Harian**: Semua route di bawah `/api/downloader/*` dilindungi `require_api_key_middleware`. API Key dapat dikirim melalui salah satu dari:
> 1. Header `Authorization: Bearer <API_KEY>`
> 2. Header `x-api-key: <API_KEY>`
> 3. Query `?apikey=<API_KEY>` (atau `?api_key=<API_KEY>`)
>
> **Limitasi**: User biasa dibatasi **1.000 request/hari** (tetap, tidak terakumulasi, reset otomatis pukul **00:00 WIB / UTC+7**). Role **`admin`** berstatus **unlimited**. Setiap respons menyertakan header `X-RateLimit-Limit`, `X-RateLimit-Remaining`, dan `X-RateLimit-Reset`.

| Method | Path | Auth | Query / Body | Exact Response Shape |
|---|---|---|---|---|
| `GET` | `/api/downloader/douyin` | **API Key** | Query: `?url=<Douyin/TikTok URL>` (+ optional `&apikey=`) | `200` `{ success: true, data: { title, thumbnail, downloads: [{ quality, type, url }], video: string[], audio?: string }, timestamp }`<br>`401` / `429` / `400` / `500` `{ success: false, message, ... }` |
| `POST` | `/api/downloader/douyin` | **API Key** | Body: `{ url: "<Douyin/TikTok URL>" }` | Same JSON shape as `GET /api/downloader/douyin` |
| `GET` | `/api/downloader/tiktok` | **API Key** | Query: `?url=<TikTok URL>` (+ optional `&apikey=`) | `200` `{ success: true, data: { title, thumbnail, downloads: [{ quality, type, url }], video: string[], audio?: string }, timestamp }`<br>`401` / `429` / `400` / `500` `{ success: false, message, ... }` |
| `POST` | `/api/downloader/tiktok` | **API Key** | Body: `{ url: "<TikTok URL>" }` | Same JSON shape as `GET /api/downloader/tiktok` |

### 4.5 Admin Management (`routes/admin/`)

| Method | Path | Auth | Query / Body | Exact Response Shape |
|---|---|---|---|---|
| `GET` | `/api/admin/overview` | Admin | — | `200` `{ success: true, data: AdminOverview }` (`total_users, total_endpoints, active_api_keys, total_traffic_human, total_traffic_bytes, daily_requests, status_breakdown, server_usage, recent_requests, admin_activities`) |
| `GET` | `/api/admin/logs` | Admin | Query: `?limit=<1..200, default 50>&q=<search>` | `200` `{ success: true, data: RequestLogRecord[] }` |
| `GET` | `/api/admin/settings` | Admin | — | `200` `{ success: true, data: { service_name, host, port, app_env, cookie_secure, cors_allowed_origins, database_path, frontend_dist, otp_enabled, smtp: { configured, host, port, from_email }, github_oauth: { configured, client_id_set, redirect_uri } } }` |
| `GET` | `/api/admin/backup` | Admin | — | `200` `application/json` download (`Content-Disposition: attachment; filename="dxd-api-backup.json"`): `{ exported_at, service, users, api_keys, endpoints, docs_articles, changelogs, recent_logs, admin_activities }` |
| `GET` | `/api/admin/users` | Admin | Query: `?q=<search across username/email/display_name>` | `200` `{ success: true, data: UserPublic[] }` |
| `POST` | `/api/admin/users` | Admin | Body: `{ username, email, password, display_name?, role? }` | `201` `{ success: true, data: UserPublic }`<br>`400` `{ success: false, message }` |
| `PATCH` | `/api/admin/users/{id}` | Admin | Path: `id`; Body: `{ role?, status?, display_name? }` | `200` `{ success: true }`<br>`400` `{ success: false, message }` (blocks self-demotion from `admin` and self-suspension) |
| `DELETE` | `/api/admin/users/{id}` | Admin | Path: `id` | `200` `{ success: true }`<br>`400` `{ success: false, message }` (blocks self-deletion) |
| `GET` | `/api/admin/endpoints` | Admin | Query: `?q=<search>` | `200` `{ success: true, data: EndpointRecord[] }` |
| `POST` | `/api/admin/endpoints` | Admin | Body: `EndpointPayload` | `201` `{ success: true, data: EndpointRecord }`<br>`400` `{ success: false, message }` |
| `PUT` | `/api/admin/endpoints/{id}` | Admin | Path: `id`; Body: `EndpointPayload` | `200` `{ success: true }`<br>`400` `{ success: false, message }` |
| `DELETE` | `/api/admin/endpoints/{id}` | Admin | Path: `id` | `200` `{ success: true }`<br>`400` `{ success: false, message }` |
| `GET` | `/api/admin/keys` | Admin | — | `200` `{ success: true, data: ApiKeyRecord[] }` |
| `POST` | `/api/admin/keys/{id}/reset` | Admin | Path: `id` | `200` `{ success: true, key_value: "dxd_live_..." }`<br>`404` `{ success: false, message }` |
| `DELETE` | `/api/admin/keys/{id}` | Admin | Path: `id` | `200` `{ success: true }`<br>`404` `{ success: false, message }` |
| `GET` | `/api/admin/docs` | Admin | — | `200` `{ success: true, data: DocArticleRecord[] }` |
| `POST` | `/api/admin/docs` | Admin | Body: `{ slug, title, category, content, version? }` | `201` `{ success: true, data: DocArticleRecord }`<br>`400` `{ success: false, message }` |
| `PUT` | `/api/admin/docs/{id}` | Admin | Path: `id`; Body: `{ slug, title, category, content, version? }` | `200` `{ success: true }`<br>`400` `{ success: false, message }` |
| `DELETE` | `/api/admin/docs/{id}` | Admin | Path: `id` | `200` `{ success: true }`<br>`400` `{ success: false, message }` |
| `GET` | `/api/admin/changelogs` | Admin | Query: `?category=<cat>&q=<search>` | `200` `{ success: true, data: ChangelogRecord[] }` (both `published` and `draft`) |
| `GET` | `/api/admin/changelogs/{id}` | Admin | Path: `id` (integer) | `200` `{ success: true, data: ChangelogRecord }` (published or draft)<br>`404` `{ success: false, message }` |
| `POST` | `/api/admin/changelogs` | Admin | Body: `ChangelogPayload` | `201` `{ success: true, data: ChangelogRecord }`<br>`400` `{ success: false, message }` |
| `PUT` | `/api/admin/changelogs/{id}` | Admin | Path: `id`; Body: `ChangelogPayload` | `200` `{ success: true }`<br>`400` `{ success: false, message }` |
| `DELETE` | `/api/admin/changelogs/{id}` | Admin | Path: `id` | `200` `{ success: true }`<br>`404` `{ success: false, message }` |

---

## 5. Request Logging Middleware (`log_api_requests`)

Logs real traffic to `request_logs` (with `status_code`, `duration_ms`, and exact response `bytes_sent`) for:
- `/api/stats`, `/health`
- `/api/auth/*`
- `/api/keys*`
- `/api/profile*`
- `/api/docs/*`
- `/api/changelogs*`
- `/api/downloader/*`

If `Authorization: Bearer <API_KEY>` is supplied and active, increments `api_keys.requests_count`, updates `last_used_at`, and attributes the log to the key owner's username; otherwise attributes to the active session user or `"guest"`.

---

## 6. SQLx Migration Guarantees

On startup (`Database::open`), SQLite opens in WAL mode with `foreign_keys = ON` and runs idempotent migrations:
1. `CREATE TABLE IF NOT EXISTS` for all 8 tables (`users`, `sessions`, `api_keys`, `endpoints`, `request_logs`, `admin_activities`, `docs_articles`, `changelogs`).
2. `PRAGMA table_info` checks adding `endpoints.request_params`, `endpoints.request_headers`, `endpoints.request_body`, and `changelogs.status` only when missing.
3. Default admin is seeded **only** if zero `role = 'admin'` accounts exist.
4. Real endpoint catalog rows are inserted by `(UPPER(method), path)` only if missing; `request_params`, `request_headers`, and `request_body` are backfilled **only** when still empty/default (`""` or `"[]"`).
5. Initial `v1.0.0` changelog is seeded **only** when `changelogs` is empty (`COUNT(*) == 0`).
