# DXD API Platform — Screenshot Preview, Browser Audit & Testing Report

Dokumentasi aktual hasil migrasi penuh **DXD API Platform** ke **Rust (Axum + SQLx async SQLite)** + **SvelteKit 2 (Svelte 5 + TypeScript + Tailwind CSS v4 + shadcn-svelte)**. Seluruh screenshot diambil langsung dari Chromium headless (Playwright) terhadap server produksi single-origin pada `http://127.0.0.1:19133` dengan database SQLite nyata ([`data/dxd_api.db`](./data/dxd_api.db)) — tanpa data dummy maupun mockup statis.

---

## 1. Inventaris Lengkap Route & Matriks Akses (Guest / User / Admin)

Seluruh guard halaman ditegakkan secara otoritatif di backend Rust ([`backend/src/routes/pages.rs`](./backend/src/routes/pages.rs)) serta dilengkapi UX guard pada layout SvelteKit.

| No. | Route | Guest | User (Login) | Admin | Status Audit (6 Viewport) |
|---:|---|---|---|---|---|
| 1 | `/` | `200 OK` | `200 OK` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 2 | `/login` | `200 OK` | `303 → /docs` | `303 → /docs` | Lulus (`0px` overflow, `0` error) |
| 3 | `/register` | `200 OK` | `303 → /docs` | `303 → /docs` | Lulus (`0px` overflow, `0` error) |
| 4 | `/endpoints` | `200 OK` | `200 OK` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 5 | `/endpoints/[id]` | `200 OK` | `200 OK` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 6 | `/changelogs` | `200 OK` | `200 OK` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 7 | `/changelogs/[id]` | `200 OK` | `200 OK` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 8 | `/docs` | `303 → /login?next=/docs` | `200 OK` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 9 | `/profile` | `303 → /login?next=/profile` | `200 OK` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 10 | `/playground` | `303 → /login?next=/playground` | `200 OK` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 11 | `/admin` | `303 → /login?next=/admin` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 12 | `/admin/users` | `303 → /login?next=/admin/users` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 13 | `/admin/endpoints` | `303 → /login?next=/admin/endpoints` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 14 | `/admin/keys` | `303 → /login?next=/admin/keys` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 15 | `/admin/changelogs` | `303 → /login?next=/admin/changelogs` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 16 | `/admin/docs` | `303 → /login?next=/admin/docs` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 17 | `/admin/logs` | `303 → /login?next=/admin/logs` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 18 | `/admin/settings` | `303 → /login?next=/admin/settings` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 19 | `/admin/monitoring` | `303 → /login?next=/admin/monitoring` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 20 | `/admin/backup` | `303 → /login?next=/admin/backup` | `303 → /docs?error=admin_only` | `200 OK` | Lulus (`0px` overflow, `0` error) |
| 21 | `/halaman-tidak-ditemukan-*` | `404` (SvelteKit 404 UI) | `404` (SvelteKit 404 UI) | `404` | Lulus (`404 Not Found`) |

---

## 2. Ringkasan Hasil Build, Backend & Browser Audit

| Kategori Pengujian | Hasil | Detail |
|---|---|---|
| Backend `cargo fmt --check` | **PASS** | Exit 0 |
| Backend `cargo clippy --all-targets --all-features -- -D warnings` | **PASS** | Exit 0, 0 warning |
| Backend `cargo test` | **PASS (14/14)** | 6 unit tests + 8 integration tests (auth, RBAC, guards, CORS, CRUD, idempoten migrasi DB lama) |
| Frontend `pnpm check` | **PASS** | `svelte-check found 0 errors and 0 warnings` |
| Frontend `pnpm build` | **PASS** | `@sveltejs/adapter-static` → `frontend/build/200.html` + 18 aset HD |
| Playwright E2E Fungsional & Keamanan (3 Sesi Terpisah) | **PASS (37/37)** | Guest, User (daftar lewat UI), Admin (`admin`) |
| Audit Viewport Responsif (20 Route × 6 Viewport) | **PASS (120/120)** | `1440px`, `1280px`, `1024px`, `768px`, `390px`, `320px` — `0px` horizontal overflow, `0` console/page/network error, `0` broken image |
| Integritas Database Existing (`data/dxd_api.db`) | **AMAN (UTUH)** | Tidak di-reset (`users: 1`, `sessions: 6`, `api_keys: 1`, `endpoints: 20`, `request_logs: 279`, `docs_articles: 2`, `changelogs: 1`) |

---

## 3. Daftar Bug Ditemukan & Status Perbaikan

Seluruh temuan dari audit otomatis Playwright maupun inspeksi visual manual telah diperbaiki dan diverifikasi ulang:

| # | Area / Route | Temuan | Perbaikan | Status |
|---|---|---|---|---|
| 1 | `/admin/changelogs` (`320px`) | Horizontal overflow `4px` (`scrollWidth=324`) akibat baris tombol footer form dan kontainer input tanpa `min-w-0`. | Menambahkan `min-w-0` dan mengubah tombol footer menjadi `grid-cols-1 sm:grid-cols-2`. | **Diperbaiki & Terverifikasi (`0px`)** |
| 2 | `/admin` (`StatusDonutChart`) | Label legenda (`2xx — OK`, `400 — Bad Request`, dst.) terpotong menjadi `2...`, `40...` pada grid 3 kolom. | Mengubah tata letak donut menjadi vertikal rapi dengan label singkat penuh (`2xx OK`, `400 Bad Req`, `401 Unauth`, `500 Server Err`). | **Diperbaiki & Terverifikasi** |
| 3 | `/docs` & `/admin` (`StatCard`) | Nilai KPI seperti `357.0 KB` dan `8 jam 12 menit` terpotong oleh badge di baris yang sama. | Memindahkan badge sejajar label dan memberi ruang penuh bagi angka KPI. | **Diperbaiki & Terverifikasi** |
| 4 | Mobile Admin Drawer (`390px`) | Badge `ADMIN` di header sidebar bertumpuk dengan tombol tutup `×` milik `Sheet`. | Menambahkan `pr-12` pada header brand khusus mode drawer mobile (`AppSidebar.svelte`). | **Diperbaiki & Terverifikasi** |
| 5 | `/playground` (`390px`) | Tab `Riwayat` terpotong di tepi kanan pada viewport mobile. | Mengubah `Tabs.List` menjadi `flex-wrap` dengan padding kompak pada layar kecil. | **Diperbaiki & Terverifikasi** |
| 6 | `/endpoints` (Desktop) | Ikon panah dropdown menyentuh huruf akhir `Semua Metode`. | Melebarkan `Select.NativeSelect` menjadi `sm:w-44`. | **Diperbaiki & Terverifikasi** |
| 7 | `/login` (Modal GitHub OAuth) | Baris `GITHUB_REDIRECT_URI` panjang terpotong di kanan blok `<pre>`. | Menambahkan `whitespace-pre-wrap break-all` pada blok kode konfigurasi. | **Diperbaiki & Terverifikasi** |

---

## 4. Screenshot — Desktop (`1440px`)

### Publik & Autentikasi
| Halaman | Screenshot |
|---|---|
| Homepage (`/`) | ![Desktop Homepage](screenshots/desktop/home.png) |
| Login Portal (`/login`) | ![Desktop Login](screenshots/desktop/login.png) |
| Register Portal (`/register`) | ![Desktop Register](screenshots/desktop/register.png) |
| Katalog Endpoint (`/endpoints`) | ![Desktop Endpoints](screenshots/desktop/endpoints.png) |
| Detail Endpoint (`/endpoints/1`) | ![Desktop Endpoint Detail](screenshots/desktop/endpoint_detail.png) |
| Timeline Changelog (`/changelogs`) | ![Desktop Changelogs](screenshots/desktop/changelogs.png) |
| Detail Changelog (`/changelogs/v1.0.0`) | ![Desktop Changelog Detail](screenshots/desktop/changelog_detail.png) |

### Portal Developer (Authenticated User)
| Halaman | Screenshot |
|---|---|
| Docs Dashboard (`/docs`) | ![Desktop Docs Dashboard](screenshots/desktop/docs.png) |
| Profil Pengguna (`/profile`) | ![Desktop Profile](screenshots/desktop/profile.png) |
| Live API Playground (`/playground`) | ![Desktop Playground](screenshots/desktop/playground.png) |

---

## 5. Screenshot — Seluruh Halaman Admin Panel (`1440px`)

| Halaman Admin | Screenshot |
|---|---|
| Admin Dashboard (`/admin`) | ![Admin Dashboard](screenshots/admin/admin_dashboard.png) |
| Manajemen User (`/admin/users`) | ![Admin Users](screenshots/admin/admin_users.png) |
| Manajemen Endpoint (`/admin/endpoints`) | ![Admin Endpoints](screenshots/admin/admin_endpoints.png) |
| Manajemen API Key (`/admin/keys`) | ![Admin Keys](screenshots/admin/admin_keys.png) |
| Kelola Changelog (`/admin/changelogs`) | ![Admin Changelogs](screenshots/admin/admin_changelogs.png) |
| Konten Dokumentasi (`/admin/docs`) | ![Admin Docs](screenshots/admin/admin_docs.png) |
| Statistik & Request Log (`/admin/logs`) | ![Admin Logs](screenshots/admin/admin_logs.png) |
| Pengaturan `config.rs` (`/admin/settings`) | ![Admin Settings](screenshots/admin/admin_settings.png) |
| Live Server Monitoring (`/admin/monitoring`) | ![Admin Monitoring](screenshots/admin/admin_monitoring.png) |
| Backup Database (`/admin/backup`) | ![Admin Backup](screenshots/admin/admin_backup.png) |

---

## 6. Screenshot — Status Autentikasi & RBAC (`auth-states/`)

| Skenario | Screenshot |
|---|---|
| Guest mengakses `/docs` → Redirect `/login?next=/docs` | ![Guest Redirect](screenshots/auth-states/guest_redirect_login.png) |
| User biasa mengakses `/admin` → Redirect `/docs?error=admin_only` | ![User Admin Denied](screenshots/auth-states/user_admin_denied.png) |
| Admin login → Masuk `/admin` | ![Admin Logged In](screenshots/auth-states/admin_logged_in.png) |

---

## 7. Screenshot — Tablet (`768px`)

| Halaman | Screenshot |
|---|---|
| Homepage (`768px`) | ![Tablet Home](screenshots/tablet/home.png) |
| Login (`768px`) | ![Tablet Login](screenshots/tablet/login.png) |
| Endpoints (`768px`) | ![Tablet Endpoints](screenshots/tablet/endpoints.png) |
| Changelogs (`768px`) | ![Tablet Changelogs](screenshots/tablet/changelogs.png) |
| Docs Dashboard (`768px`) | ![Tablet Docs](screenshots/tablet/docs.png) |
| Profile (`768px`) | ![Tablet Profile](screenshots/tablet/profile.png) |
| Playground (`768px`) | ![Tablet Playground](screenshots/tablet/playground.png) |
| Admin Dashboard (`768px`) | ![Tablet Admin Dashboard](screenshots/tablet/admin_dashboard.png) |
| Admin Users (`768px`) | ![Tablet Admin Users](screenshots/tablet/admin_users.png) |
| Admin Changelogs (`768px`) | ![Tablet Admin Changelogs](screenshots/tablet/admin_changelogs.png) |
| Admin Monitoring (`768px`) | ![Tablet Admin Monitoring](screenshots/tablet/admin_monitoring.png) |

---

## 8. Screenshot — Mobile (`390px`)

| Halaman | Screenshot |
|---|---|
| Homepage (`390px`) | ![Mobile Home](screenshots/mobile/home.png) |
| Login (`390px`) | ![Mobile Login](screenshots/mobile/login.png) |
| Endpoints (`390px`) | ![Mobile Endpoints](screenshots/mobile/endpoints.png) |
| Changelogs (`390px`) | ![Mobile Changelogs](screenshots/mobile/changelogs.png) |
| Docs Dashboard (`390px`) | ![Mobile Docs](screenshots/mobile/docs.png) |
| Profile (`390px`) | ![Mobile Profile](screenshots/mobile/profile.png) |
| Playground (`390px`) | ![Mobile Playground](screenshots/mobile/playground.png) |
| Admin Dashboard (`390px`) | ![Mobile Admin Dashboard](screenshots/mobile/admin_dashboard.png) |
| Admin Users (`390px`) | ![Mobile Admin Users](screenshots/mobile/admin_users.png) |
| Admin Changelogs (`390px`) | ![Mobile Admin Changelogs](screenshots/mobile/admin_changelogs.png) |
| Admin Monitoring (`390px`) | ![Mobile Admin Monitoring](screenshots/mobile/admin_monitoring.png) |

---

## 9. Screenshot — State Interaktif (`interactive-states/`)

| State Interaktif | Screenshot |
|---|---|
| Validasi Galat Login (Password Salah) | ![Login Validation Error](screenshots/interactive-states/login_validation_error.png) |
| Modal Alert Konfigurasi GitHub OAuth | ![GitHub OAuth Modal](screenshots/interactive-states/github_oauth_modal.png) |
| Modal Lupa Password (Cek SMTP) | ![Forgot Password Modal](screenshots/interactive-states/forgot_password_modal.png) |
| Empty State Pencarian Endpoint | ![Endpoints Empty State](screenshots/interactive-states/endpoints_empty_state.png) |
| Halaman 404 Not Found Aktual | ![404 Not Found](screenshots/interactive-states/not_found_404.png) |
| Mobile Drawer Navigasi Publik (`390px`) | ![Mobile Public Drawer](screenshots/interactive-states/mobile_public_drawer.png) |
| Mobile Drawer Sidebar Aplikasi (`390px`) | ![Mobile App Drawer](screenshots/interactive-states/mobile_app_drawer.png) |
| Mobile Drawer Sidebar Admin (`390px`) | ![Mobile Admin Drawer](screenshots/interactive-states/mobile_admin_drawer.png) |
| Dropdown User Topbar Terbuka | ![Topbar User Dropdown](screenshots/interactive-states/topbar_user_dropdown.png) |
| Modal Edit Profil & Picker Avatar HD | ![Profile Edit Modal](screenshots/interactive-states/profile_edit_modal.png) |
| Tab API Key Aktif (Pembuatan Key Nyata) | ![Profile API Keys Tab](screenshots/interactive-states/profile_apikeys_tab.png) |
| Tab Statistik Profil (Grafik 7 Hari Nyata) | ![Profile Statistik Tab](screenshots/interactive-states/profile_statistik_tab.png) |
| Live Response Playground (`GET /api/stats`) | ![Playground Live Response](screenshots/interactive-states/playground_live_response.png) |
| Tab Daftar Endpoint di Playground | ![Playground Endpoint List](screenshots/interactive-states/playground_endpoint_list.png) |
| Modal Tambah Endpoint Admin | ![Admin Endpoint Modal](screenshots/interactive-states/admin_endpoint_modal.png) |
| Tab Preview Markdown Changelog Admin | ![Admin Changelog Preview](screenshots/interactive-states/admin_changelog_preview.png) |
