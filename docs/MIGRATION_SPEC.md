# DXD API Platform — Migration Spec (shared contract for backend & frontend)

Source of truth for the SvelteKit + SQLx migration. Read this fully before coding.
User decisions: (1) **Full migration rusqlite → SQLx (async)**, (2) **SvelteKit adapter-static, built to
`frontend/build`, served by Axum on port 19133 (same origin)**, (3) **legacy HTML archived in `legacy/static/`**.

## 0. Hard rules
- NEVER reset/delete `data/dxd_api.db` (backup exists at `data/backups/dxd_api_pre_sveltekit_20261209.db`).
  All schema changes are idempotent migrations (`CREATE TABLE IF NOT EXISTS`, `ALTER TABLE ... ADD COLUMN`
  guarded by `PRAGMA table_info`), all seeds are "insert if missing".
- ZERO dummy/mock data. No fake users, logs, stats, endpoints, chart baselines. Empty DB → empty state UI.
- Keep every existing API contract (paths, methods, JSON shapes). Only ADD fields/endpoints listed below.
- Language of UI copy: Indonesian (as in legacy pages).
- Existing DB rows reference images as `/assets/<file>.png` (avatar_url, cover_image). Axum MUST keep serving
  `/assets/*` (alias of the frontend images dir) so stored data keeps working. Frontend code uses `/images/<file>`
  for its own static references; values coming from DB are rendered as-is.

## 1. Layout
```
api-rust-stats/
├── backend/            Cargo.toml, build.rs, src/{main,config,db,auth,models,system}.rs, src/routes/{mod,pages}.rs,
│                       src/routes/{auth,user,docs,admin,other}/*.rs, tests/*.rs
├── frontend/           SvelteKit (Svelte 5, TS, Tailwind v4, shadcn-svelte, lucide-svelte), adapter-static
│   └── static/images/  HD assets (copied from legacy/static/assets)
├── data/dxd_api.db     existing DB (gitignored)
├── legacy/static/      archived old HTML/CSS/assets (design reference only — do not serve)
├── screenshots/{desktop,tablet,mobile,auth-states,admin,interactive-states}/
├── docs/               this spec, audit report
├── .env.example, README.md
```

## 2. Paths/config (backend)
- `DATABASE_PATH` default: `<project root>/data/dxd_api.db` resolved via `env!("CARGO_MANIFEST_DIR")/../data/dxd_api.db`
  when env not set (relative env values resolved against CWD as before).
- `FRONTEND_DIST` default: `<CARGO_MANIFEST_DIR>/../frontend/build`.
- `APP_ENV` (`development`|`production`), `COOKIE_SECURE` (bool; default true when APP_ENV=production).
- `CORS_ALLOWED_ORIGINS` comma list (default: `http://localhost:5173,http://127.0.0.1:5173` for vite dev);
  replace `CorsLayer::permissive()` with explicit origins + `allow_credentials(true)`.
- Session cookie `dxd_session`: `HttpOnly; SameSite=Lax; Path=/` + `Secure` when COOKIE_SECURE.

## 3. Page serving (Axum, server-side guards — NOT client-only)
SvelteKit is built in SPA mode (`ssr=false`, `fallback: '200.html'`). Axum:
- Serves `FRONTEND_DIST` static files (`/_app/*`, `/images/*`, favicon, etc.) and `/assets/*` → `FRONTEND_DIST/images`.
- Page routes return `200.html` after guard check:

| Page route | Guard | On fail |
|---|---|---|
| `/`, `/endpoints`, `/endpoints/{id}`, `/changelogs`, `/changelogs/{id}` | public | — |
| `/login`, `/register` | guest (logged-in → 303 `/docs`) | — |
| `/docs`, `/profile`, `/playground` | logged-in user | 303 `/login?next=<path>` |
| `/admin`, `/admin/users`, `/admin/endpoints`, `/admin/keys`, `/admin/changelogs`, `/admin/docs`, `/admin/logs`, `/admin/settings`, `/admin/monitoring`, `/admin/backup` | role admin | not logged in → `/login?next=<path>`; user → `/docs?error=admin_only` |
- Unknown non-API paths → status **404** with `200.html` body (SvelteKit renders its error page). Unknown `/api/*` → JSON 404 `{"success":false,"message":"Endpoint tidak ditemukan"}`.
- Legacy redirects: none needed (same paths).

## 4. Existing API (keep exactly)
`GET /health`, `GET /api/stats` (exact device JSON schema, Indonesian uptime),
`GET /api/auth/config`, `POST /api/auth/register`, `POST /api/auth/login`, `POST /api/auth/logout`, `GET /api/auth/me`,
`GET /api/auth/github`, `POST /api/auth/forgot-password`,
`GET|POST /api/keys`, `DELETE /api/keys/{id}`, `GET|PATCH /api/profile`,
`GET /api/docs/overview`, `GET /api/docs/endpoints`, `GET /api/changelogs`, `GET /api/changelogs/rss`,
`GET|POST /api/admin/users`, `PATCH|DELETE /api/admin/users/{id}`,
`GET|POST /api/admin/endpoints`, `PUT|DELETE /api/admin/endpoints/{id}`,
`GET /api/admin/keys`, `POST /api/admin/keys/{id}/reset`, `DELETE /api/admin/keys/{id}`,
`GET|POST /api/admin/docs`, `PUT|DELETE /api/admin/docs/{id}`,
`GET|POST /api/admin/changelogs`, `PUT|DELETE /api/admin/changelogs/{id}`,
`GET /api/admin/overview`, `GET /api/admin/logs?limit&q`, `GET /api/admin/settings`, `GET /api/admin/backup`.
Response envelope: `{ "success": bool, "data"?: ..., "message"?: string }` (check each handler for exact shape).

## 5. ADDITIONS (backend implements, frontend consumes)
1. **Endpoints doc fields** — migration adds to `endpoints`: `request_params TEXT NOT NULL DEFAULT '[]'`,
   `request_headers TEXT NOT NULL DEFAULT '[]'`, `request_body TEXT NOT NULL DEFAULT ''`.
   JSON arrays of `{ "name": str, "in": "query"|"path"|"header", "type": str, "required": bool, "description": str }`.
   `EndpointRecord` + `EndpointPayload` gain `request_params`, `request_headers` (serialized as JSON arrays, not strings)
   and `request_body` (string, example JSON). Backfill ONLY rows whose value is still default with the TRUE contract
   of the real route (e.g. `/api/auth/login` body `{"identifier":"admin","password":"...","remember_me":true}`),
   derived from the actual handler code. Also insert-if-missing catalog rows for real routes not yet in the table
   (`/api/profile` GET & PATCH, `/api/changelogs` GET, `/api/changelogs/{id}` GET).
2. **Endpoint detail**: `GET /api/docs/endpoints/{id}` → `{success, data: EndpointRecord}` (404 if missing).
   `GET /api/docs/endpoints` keeps working; accepts optional `?q=`.
   Check existing auth requirement of `/api/docs/*` and keep it (if currently public keep public).
3. **Changelog status & detail**: migration adds `status TEXT NOT NULL DEFAULT 'published'` (`published`|`draft`).
   `ChangelogRecord`/`ChangelogPayload` gain `status` (payload default `published`).
   Public `GET /api/changelogs` + RSS return only `published`; admin list returns all.
   New `GET /api/changelogs/{id}` → published only (404 otherwise). Admin `GET /api/admin/changelogs/{id}` → any.
   Initial real `v1.0.0` changelog seeded only when table empty (existing behaviour).
   Categories (fixed list used by UI): `Rilis Utama`, `Fitur Baru`, `Peningkatan`, `Perbaikan`, `Keamanan`, `Lainnya`.
4. **Admin users**: `GET /api/admin/users?q=` optional search filter (username/email/display_name).
   `PATCH /api/admin/users/{id}` keeps role/status/display_name. Admin cannot delete/demote themselves (400).
5. **Admin endpoint toggle**: status field already exists (`active`|`deprecated`|`maintenance`) via PUT.
6. Everything else unchanged. Pagination is client-side over the full lists (lists are small); keep `limit` on logs.

## 6. Frontend routes (SvelteKit filesystem)
`/`, `/login`, `/register`, `/docs` (user dashboard: account info, real usage from /api/profile, key overview,
quick links, latest changelogs, live /api/stats), `/profile` (tabs Informasi/API Key/Statistik/Aktivitas, edit profile
modal, create/delete keys), `/playground` (real fetch request builder: endpoint selector from /api/docs/endpoints,
method, URL + path/query params, headers editor, body editor, send, status/time/size/headers/body viewer, history in
localStorage of the user's OWN real requests only), `/endpoints` (search, category filter, pagination),
`/endpoints/[id]`, `/changelogs` (filter, timeline), `/changelogs/[id]`,
`/admin` (overview), `/admin/users`, `/admin/endpoints`, `/admin/keys`, `/admin/changelogs` (CRUD + status + markdown
preview), `/admin/docs`, `/admin/logs`, `/admin/settings` (read-only real config status), `/admin/monitoring`
(5s live /api/stats + hardware), `/admin/backup` (download JSON).
Client guard in `+layout.ts` for UX, but server guard above is authoritative.

## 7. Design system
Obsidian-Crimson premium dark DxD theme — reference `legacy/static/css/theme.css`, the legacy pages, and mockups in
`/home/antigravity/*.png`, `/home/antigravity/upload/6d015573-020d-4bd6-bf01-a7c11f5785f6/*.png`.
Assets in `frontend/static/images/`: logo, home-hero, hero-rias, hero-rias-reach, hero-akeno, admin-hero-rias,
login-bg, akeno-sidebar, akeno-admin, asia-corner, avatar-rias, avatar-user, bat-wings, magic-circle (alpha),
cover-rias/akeno/asia/koneko. Vary characters per page (no placeholder images).
Responsive: 1440/1280/1024/768/390/320 — sidebar → drawer < 1024px, no horizontal overflow, tables → cards/scroll.

## 8. Dev workflow
- Backend: `cd backend && cargo run` (port 19133). Frontend dev: `cd frontend && pnpm dev` (5173, vite proxy for
  `/api`, `/health`, `/assets` → 19133). Prod: `pnpm build` then Axum serves `frontend/build`.
- Default admin: `admin` / `admin123` (from .env/config).
