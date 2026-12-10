# High School DxD — Web API Platform (Rust Axum + SQLx + SvelteKit)

Platform dokumentasi, manajemen, dan pengujian REST API bergaya Obsidian-Crimson berbasis **Rust (Axum + Tokio + SQLx async SQLite + Argon2 + Sysinfo)** untuk backend dan **SvelteKit (Svelte 5 + TypeScript + Tailwind CSS v4 + shadcn-svelte + Lucide)** untuk frontend.

Seluruh halaman menggunakan **data aktual dari SQLite dan sistem operasi** (nol data dummy/mock), autentikasi cookie sesi `HttpOnly`, otorisasi berbasis role (Guest, User, Admin) yang ditegakkan di sisi server, serta mendukung tampilan responsif penuh dari `320px` hingga `1440px`.

---

## Arsitektur & Struktur Proyek

```text
api-rust-stats/
├── backend/                     # Backend utama (Rust + Axum + SQLx async)
│   ├── Cargo.toml
│   ├── build.rs                 # Menyisipkan versi rustc saat kompilasi
│   ├── src/
│   │   ├── lib.rs               # AppState & build_app() router builder
│   │   ├── main.rs              # Entrypoint server HTTP
│   │   ├── config.rs            # Loader konfigurasi .env (DB, CORS, Cookie, SMTP, GitHub)
│   │   ├── db.rs                # SQLx SqlitePool (WAL), migrasi idempoten, CRUD, Argon2
│   │   ├── auth.rs              # Cookie session, require_user / require_admin, auth handlers
│   │   ├── models.rs            # Struct request & response JSON
│   │   ├── system.rs            # Telemetri real-time via sysinfo (/api/stats & /health)
│   │   └── routes/
│   │       ├── mod.rs           # Penggabungan seluruh router modular
│   │       ├── pages.rs         # SPA serving (frontend/build) + server-side route guards
│   │       ├── auth/            # /api/auth/*
│   │       ├── user/            # /api/profile, /api/keys*
│   │       ├── docs/            # /api/docs/*, /api/changelogs*
│   │       ├── admin/           # /api/admin/* (users, endpoints, keys, changelogs, docs, logs, settings, backup)
│   │       └── other/           # /health, /api/stats
│   └── tests/
│       └── integration_tests.rs # Integration tests (auth, RBAC, guards, CRUD, migrasi DB lama)
│
├── frontend/                    # Frontend SPA (SvelteKit 2 + Svelte 5 + TS + Tailwind v4 + shadcn-svelte)
│   ├── package.json
│   ├── svelte.config.js         # @sveltejs/adapter-static (fallback: 200.html)
│   ├── vite.config.ts           # Proxy dev /api, /health, /assets -> 127.0.0.1:19133
│   ├── components.json          # Konfigurasi shadcn-svelte
│   ├── static/images/           # 18 aset karakter & branding HD
│   └── src/
│       ├── app.css              # Tema Obsidian-Crimson & token shadcn-svelte
│       ├── lib/
│       │   ├── api/             # Centralized typed REST API client
│       │   ├── components/      # ui/* (18 shadcn primitives), shared, user/*, admin/*
│       │   ├── layouts/         # PublicLayout, AppLayout, AdminLayout
│       │   ├── stores/          # Svelte 5 rune session store
│       │   ├── types/           # Kontrak TypeScript API lengkap
│       │   └── utils/           # Formatter ID, Markdown renderer aman, normalisasi aset
│       └── routes/              # Filesystem routing publik, auth, user (app), & admin
│
├── data/
│   ├── dxd_api.db               # Database SQLite aktual (tidak dimasukkan ke Git)
│   └── backups/                 # Snapshot backup database
├── docs/
│   ├── MIGRATION_SPEC.md        # Spesifikasi migrasi bersama
│   ├── BACKEND_NOTES.md         # Inventaris API & skema backend lengkap
│   └── FRONTEND_CONVENTIONS.md  # Konvensi komponen & layout frontend
├── screenshots/                 # Screenshot aktual hasil pengujian browser (desktop/tablet/mobile/interactive)
├── screenshots_preview.md       # Dokumentasi audit route, pengujian, bug, & screenshot aktual
├── .env.example                 # Contoh konfigurasi environment
└── README.md
```

---

## Inventaris Route Halaman

Seluruh guard halaman ditegakkan secara otoritatif di backend Rust (`backend/src/routes/pages.rs`) selain guard UX di sisi SvelteKit:

| Route | Akses | Kebijakan Redirect Server |
|---|---|---|
| `/` | Publik | — |
| `/endpoints`, `/endpoints/[id]` | Publik / User | — |
| `/changelogs`, `/changelogs/[id]` | Publik / User | — |
| `/login`, `/register` | Guest | Jika sudah login → `303 /docs` |
| `/docs`, `/profile`, `/playground` | User (Login) | Guest → `303 /login?next=<path>` |
| `/admin`, `/admin/users`, `/admin/endpoints`, `/admin/keys`, `/admin/changelogs`, `/admin/docs`, `/admin/logs`, `/admin/settings`, `/admin/monitoring`, `/admin/backup` | Admin Only | Guest → `303 /login?next=<path>`; Non-admin → `303 /docs?error=admin_only` |

Daftar lengkap seluruh endpoint REST API (40+ handler termasuk `GET /api/stats`, `GET /health`, Auth, User Profile & API Keys, Docs, Changelogs + RSS, serta Admin CRUD) tersedia di [`docs/BACKEND_NOTES.md`](./docs/BACKEND_NOTES.md).

---

## Prasyarat & Instalasi

- **Rust** (`cargo`, `rustc` edisi 2024 / `>= 1.85`)
- **Node.js** `>= 22` dan **pnpm** `>= 10`

1. Salin berkas contoh environment dan sesuaikan variabel seperlunya:
   ```bash
   cp .env.example .env
   ```
2. Pasang dependensi frontend:
   ```bash
   cd frontend && pnpm install
   ```

### Variabel Environment Utama (`.env.example`)

| Variabel | Default | Keterangan |
|---|---|---|
| `HOST` / `PORT` | `0.0.0.0` / `19133` | Alamat dan port bind server Rust Axum |
| `APP_ENV` | `development` | Set `production` di server produksi |
| `COOKIE_SECURE` | `true` saat `production` | Mengaktifkan flag `Secure` pada cookie `dxd_session` |
| `CORS_ALLOWED_ORIGINS` | `http://localhost:5173,http://127.0.0.1:5173` | Daftar origin CORS eksplisit (dengan credentials) |
| `DATABASE_PATH` | `data/dxd_api.db` | Lokasi SQLite (migrasi otomatis idempoten, tidak mereset data lama) |
| `FRONTEND_DIST` | `frontend/build` | Output build `adapter-static` SvelteKit |
| `ADMIN_USERNAME` / `ADMIN_EMAIL` / `ADMIN_PASSWORD` | `admin` / `admin@dxd.docs` / `admin123` | Hanya dibuat otomatis saat pertama kali jika belum ada akun role `admin` |
| `SMTP_*` | *(kosong)* | Kosong = Verifikasi OTP nonaktif secara default |
| `GITHUB_CLIENT_ID` / `GITHUB_CLIENT_SECRET` | *(kosong)* | Kosong = Tombol Login GitHub menampilkan modal peringatan konfigurasi |

> **Keamanan**: Jangan pernah memasukkan file `.env` atau secret produksi ke repositori Git.

---

## Mode Development

Jalankan backend Rust dan Vite dev server secara terpisah (Vite mem-proxy `/api`, `/health`, dan `/assets` ke backend di port `19133`):

```bash
# Terminal 1 — Backend Rust (port 19133)
cd backend
cargo run

# Terminal 2 — Frontend SvelteKit Dev (port 5173)
cd frontend
pnpm dev
```

---

## Build & Deployment Production (Single-Origin)

Pada mode production, SvelteKit di-build sebagai SPA statis (`frontend/build/200.html` + aset) dan disajikan langsung oleh server Rust Axum pada satu origin sehingga cookie `HttpOnly` + `SameSite=Lax` bekerja optimal tanpa kebutuhan proses Node.js terpisah:

```bash
# 1. Build frontend production
cd frontend
pnpm install --frozen-lockfile
pnpm check
pnpm build

# 2. Build backend release binary
cd ../backend
cargo build --release

# 3. Jalankan di production (dengan HTTPS reverse proxy)
APP_ENV=production COOKIE_SECURE=true ./target/release/api-rust-stats
```

### Deployment Menggunakan Docker

Tersedia `Dockerfile` multi-stage (build SvelteKit + Rust `--release` ke image `debian:bookworm-slim` non-root) dan `docker-compose.yml` dengan volume persisten `./data:/app/data` serta healthcheck otomatis:

```bash
# Build & jalankan container di background (default port 19133)
docker compose up -d --build

# Lihat status & healthcheck container
docker compose ps

# Lihat log server
docker compose logs -f dxd-api
```

---

## Verifikasi & Pengujian

### Backend (Rust)
```bash
cd backend
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

### Frontend (SvelteKit + TypeScript)
```bash
cd frontend
pnpm check
pnpm build
```

Lihat [`screenshots_preview.md`](./screenshots_preview.md) untuk hasil pengujian E2E 3 role (Guest, User, Admin), audit responsif 6 viewport (`1440px`, `1280px`, `1024px`, `768px`, `390px`, `320px`), daftar bug yang ditemukan & diperbaiki, serta seluruh screenshot aktual.
