# DXD API Platform — Frontend Conventions

Panduan standar pengembangan untuk seluruh halaman SvelteKit di `frontend/`.
Dokumen ini melengkapi kontrak utama di [`docs/MIGRATION_SPEC.md`](./MIGRATION_SPEC.md).

---

## 1. Stack & Mode Build

- **Framework**: SvelteKit 2 + Svelte 5 (**Runes wajib**: `$state`, `$derived`, `$effect`, `$props`, `$bindable`).
- **Bahasa**: Strict TypeScript (`strict: true` di `frontend/tsconfig.json`).
- **Styling**: Tailwind CSS v4 (`@tailwindcss/vite`) + tema Obsidian-Crimson di `src/app.css`.
- **UI Primitives**: shadcn-svelte berbasis `bits-ui` v2 + `tailwind-variants` + `svelte-sonner` + `lucide-svelte`.
- **Deployment / SPA Mode**:
  - `svelte.config.js` menggunakan `@sveltejs/adapter-static` dengan `pages: 'build'`, `assets: 'build'`, `fallback: '200.html'`.
  - Root `src/routes/+layout.ts` mengatur `export const ssr = false; export const prerender = false;`.
  - Dev server (`pnpm dev` port `5173`) mem-proxy `/api`, `/health`, dan `/assets` ke `http://127.0.0.1:19133`.
- **Verifikasi wajib sebelum commit**:
  ```bash
  cd /home/antigravity/api-rust-stats/frontend
  pnpm check   # Wajib 0 error
  pnpm build   # Wajib menghasilkan frontend/build/200.html
  ```

---

## 2. Sistem Layout & Struktur Route

| Area | Layout | Guard | Route |
|---|---|---|---|
| Publik | `PublicLayout.svelte` (dipakai langsung per halaman) | Publik | `/`, `/endpoints`, `/endpoints/[id]`, `/changelogs`, `/changelogs/[id]` |
| Auth Portal | Standalone `AuthPortal.svelte` | Guest (user login → `/docs` atau `/admin`) | `/login`, `/register` |
| Portal Developer | `src/routes/(app)/+layout.svelte` (`AppLayout`) | Wajib login (`→ /login?next=...`) | `/docs`, `/profile`, `/playground` |
| Admin Panel | `src/routes/admin/+layout.svelte` (`AdminLayout`) | Wajib role `admin` (guest → `/login?next=...`, non-admin → `/docs?error=admin_only`) | `/admin`, `/admin/users`, `/admin/endpoints`, `/admin/keys`, `/admin/changelogs`, `/admin/docs`, `/admin/logs`, `/admin/settings`, `/admin/monitoring`, `/admin/backup` |

> **Catatan parameter detail route**: Sesuai kontrak `MIGRATION_SPEC.md` Bagian 5 & 6 (`/api/docs/endpoints/{id}` dan `/api/changelogs/{id}`), route dinamis menggunakan `[id]` (`src/routes/endpoints/[id]/+page.svelte` dan `src/routes/changelogs/[id]/+page.svelte`). Akses nilai ID dengan `page.params.id` dari `$app/state`.

> **Catatan guard**: Guard pada `(app)/+layout.svelte` dan `admin/+layout.svelte` adalah guard UX sisi klien. Guard otoritatif tetap ditegakkan di backend Axum (`MIGRATION_SPEC.md` Bagian 3).

---

## 3. shadcn-svelte UI Primitives (`$lib/components/ui/*`)

Semua 18 primitif tersedia dan sudah bertema Obsidian-Crimson:

| Modul | Pola Import | Catatan |
|---|---|---|
| Button | `import { Button } from '$lib/components/ui/button';` | `variant`: `'default' \| 'destructive' \| 'outline' \| 'secondary' \| 'ghost' \| 'link'`, `size`: `'default' \| 'sm' \| 'lg' \| 'icon'`. Mendukung `href` (anchor) atau `onclick` (button). |
| Input | `import { Input } from '$lib/components/ui/input';` | Mendukung `bind:value`. |
| Label | `import { Label } from '$lib/components/ui/label';` | Label form dengan warna `#dac6ce`. |
| Textarea | `import { Textarea } from '$lib/components/ui/textarea';` | Mendukung `bind:value`. |
| Select | `import * as Select from '$lib/components/ui/select';` | `Select.Root` (`type="single"` + `bind:value`), `Select.Trigger`, `Select.Content`, `Select.Item`. Tersedia juga `Select.NativeSelect` untuk `<select>` standar sederhana. |
| Dialog | `import * as Dialog from '$lib/components/ui/dialog';` | `Dialog.Root` (`bind:open`), `Dialog.Trigger`, `Dialog.Content`, `Dialog.Header`, `Dialog.Title`, `Dialog.Description`, `Dialog.Footer`, `Dialog.Close`. |
| Dropdown Menu | `import * as DropdownMenu from '$lib/components/ui/dropdown-menu';` | `DropdownMenu.Root`, `Trigger`, `Content`, `Item` (`onSelect`, `variant="destructive"`), `Label`, `Separator`. |
| Tabs | `import * as Tabs from '$lib/components/ui/tabs';` | `Tabs.Root` (`bind:value`), `Tabs.List`, `Tabs.Trigger`, `Tabs.Content`. |
| Card | `import * as Card from '$lib/components/ui/card';` | `Card.Root` (`interactive?: boolean`), `Card.Header`, `Card.Title`, `Card.Description`, `Card.Content`, `Card.Footer`. |
| Table | `import * as Table from '$lib/components/ui/table';` | `Table.Root` (sudah dibungkus `overflow-x-auto`), `Header`, `Body`, `Footer`, `Head`, `Row`, `Cell`, `Caption`. |
| Badge | `import { Badge } from '$lib/components/ui/badge';` | `variant`: `'default' \| 'secondary' \| 'destructive' \| 'outline' \| 'success' \| 'warning' \| 'info'`. |
| Sheet | `import * as Sheet from '$lib/components/ui/sheet';` | Drawer responsif (`side="left" \| "right" \| "top" \| "bottom"`). |
| Skeleton | `import { Skeleton } from '$lib/components/ui/skeleton';` | Placeholder loading dengan warna obsidian `#2a101b`. |
| Separator | `import { Separator } from '$lib/components/ui/separator';` | Garis pemisah horizontal/vertikal tipis crimson. |
| Switch | `import { Switch } from '$lib/components/ui/switch';` | Mendukung `bind:checked`. |
| Avatar | `import * as Avatar from '$lib/components/ui/avatar';` | `Avatar.Root`, `Avatar.Image`, `Avatar.Fallback`. |
| Alert | `import * as Alert from '$lib/components/ui/alert';` | `variant`: `'default' \| 'destructive' \| 'warning' \| 'success' \| 'info'`. |
| Toast (Sonner) | `import { toast } from '$lib/components/ui/sonner';` | `<Toaster />` sudah dipasang sekali di root `+layout.svelte`. Panggil `toast.success(...)`, `toast.error(...)`, `toast.info(...)`. |

---

## 4. Komponen Platform Reusable (`$lib/components/*`)

- `PageHero.svelte`: Banner hero dengan `eyebrow`, `title`, `accentTitle`, `subtitle`, `image`, snippet `actions`, snippet `badge`.
- `StatCard.svelte`: Kartu KPI dengan `label`, `value`, `hint`, `icon`, `href`, `badge`.
- `MethodBadge.svelte`: Badge metode HTTP (`GET`, `POST`, `PUT`, `PATCH`, `DELETE`).
- `StatusBadge.svelte`: Badge status HTTP (`200`, `401`, `404`, `500`) maupun status semantik (`active`, `published`, `draft`, `deprecated`, `maintenance`, `suspended`, `online`, `offline`, `admin`, `user`) + opsional `dot={true}`.
- `EmptyState.svelte`: Tampilan kosong saat database nyata belum memiliki data (`title`, `description`, `icon`, snippet `action`).
- `ErrorState.svelte`: Tampilan galat dengan tombol `Coba Lagi` (`title`, `message`, `onRetry`).
- `LoadingState.svelte`: Skeleton/spinner (`variant`: `'cards' | 'table' | 'page' | 'inline'`, `count`, `label`).
- `ConfirmDialog.svelte`: Modal konfirmasi hapus/reset (`bind:open`, `title`, `description`, `confirmLabel`, `destructive`, `loading`, `onConfirm`).
- `CodeBlock.svelte`: Penampil kode/JSON dengan tombol salin + opsi `prettyJson={true}`.
- `Pagination.svelte`: Paginasi sisi klien Bahasa Indonesia (`page`, `totalItems`, `pageSize`, `onPageChange`).
- `SearchInput.svelte`: Input pencarian dengan tombol hapus dan hint shortcut (`bind:value`, `placeholder`, `shortcutHint`, `onSubmit`).
- `MarkdownView.svelte`: Renderer Markdown aman (meng-escape raw HTML terlebih dahulu via `$lib/utils/markdown.ts`).
- `PublicNavbar.svelte`, `AppSidebar.svelte`, `Topbar.svelte`: Komponen navigasi utama.

---

## 5. API Client & Session Store

### API Client (`$lib/api`)
Selalu gunakan modul domain di `$lib/api`:
```ts
import {
  authApi,
  profileApi,
  keysApi,
  docsApi,
  changelogsApi,
  statsApi,
  adminApi,
  ApiError,
  resolveAssetUrl
} from '$lib/api';
```
- Semua request memakai `credentials: 'include'` agar cookie sesi `dxd_session` (`HttpOnly`) dikirim otomatis.
- Galat HTTP/envelope melempar `ApiError` (`err.status`, `err.message`, `err.payload`).
- `docsApi` & `adminApi` menormalisasi `request_params`, `request_headers`, `request_body`, dan `status` secara defensif.
- **Aturan Nol Data Palsu**: Jangan pernah menyediakan angka/array fallback palsu jika respons kosong atau gagal. Tampilkan `EmptyState` saat list kosong dan `ErrorState` saat gagal memuat.

### Session Store (`$lib/stores/session.svelte.ts`)
```ts
import { session } from '$lib/stores/session.svelte';

// Properti reaktif (Svelte 5 runes):
session.user            // UserPublic | null
session.apiKeys         // ApiKeyRecord[]
session.loading         // boolean
session.initialized     // boolean
session.isAuthenticated // boolean
session.isAdmin         // boolean

// Aksi:
await session.loadSession();
await session.refreshSession();
await session.logout();
```

---

## 6. Tema Obsidian-Crimson & Utilitas

Palet inti di `src/app.css`:
- Background void: `#0b0306` (`--bg-void`), main: `#11050a`, sidebar: `#15060c`, card: `#14060c`.
- Aksen utama crimson: `#ff2b5e` (`--crimson`), mid: `#e11d48`, deep: `#9f1239`.
- Kelas utilitas global:
  - `.dxd-surface`: Latar gradien radial Obsidian-Crimson.
  - `.dxd-card` & `.dxd-card-interactive`: Kartu kaca gelap berborder crimson neon.
  - `.dxd-btn-crimson`: Tombol gradien crimson menyala.
  - `.dxd-nav-pill-active`: Status aktif navigasi sidebar & navbar.
  - `.dxd-crimson-glow`: Cahaya teks crimson pada judul display.
  - `.dxd-markdown`: Gaya tipografi untuk konten Markdown ter-render.

Utilitas format (`$lib/utils/format.ts`):
- `formatDateId(date, { longMonth?, includeTime? })`
- `formatDateTimeId(date)`
- `relativeTimeId(date)`
- `formatBytes(bytes)`
- `formatNumberId(num)`
- `httpStatusClass(code)` / `formatJsonSafe(raw)`

---

## 7. Aset HD & Normalisasi URL

Semua 18 aset PNG berada di `frontend/static/images/` dan dapat direferensikan dengan `/images/<nama>.png`.
Nilai yang datang dari database SQLite (seperti `user.avatar_url` atau `changelog.cover_image`) sering berformat `/assets/<nama>.png` — **selalu bungkus dengan `resolveAssetUrl(value, fallback)`** dari `$lib/api` atau `$lib/utils/assets`:

```svelte
<img src={resolveAssetUrl(user.avatar_url, '/images/avatar-user.png')} alt={user.display_name} />
```

Daftar aset tersedia (`frontend/static/images/`):
- **Logo & Ornamen**: `logo.png`, `bat-wings.png`, `magic-circle.png`
- **Hero Banners**: `home-hero.png` (Homepage), `login-bg.png` (Auth Portal), `hero-rias.png` (Docs / Logs), `hero-rias-reach.png` (Endpoint Detail / Playground / Keys), `hero-akeno.png` (Endpoints / Profile / Admin Docs / Backup), `admin-hero-rias.png` (Admin Dashboard / Users / Changelogs / Monitoring)
- **Side/Corner Artwork**: `akeno-sidebar.png`, `akeno-admin.png`, `asia-corner.png`
- **Avatar & Cover Changelog**: `avatar-rias.png`, `avatar-user.png`, `cover-rias.png`, `cover-akeno.png`, `cover-asia.png`, `cover-koneko.png`

---

## 8. Aturan Responsif & Bahasa

- **Target breakpoint**: `1440px`, `1280px`, `1024px`, `768px`, `390px`, `320px`.
- **Nol overflow horizontal**: `html, body` menggunakan `overflow-x: clip`. Gunakan `min-w-0`, `truncate`, `break-all`/`break-words` pada URL panjang/API Key, dan bungkus tabel lebar dengan `<Table.Root>` (sudah memiliki `overflow-x-auto`) atau ubah menjadi stacked cards di layar kecil (`< 640px`).
- **Sidebar**: Tetap `244px` di desktop (`>= 1024px` / `lg`), otomatis menjadi drawer `<Sheet>` di bawah `1024px`.
- **Bahasa UI**: 100% Bahasa Indonesia yang konsisten, jelas, dan ramah developer.
