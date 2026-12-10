<script lang="ts">
	import { onMount } from 'svelte';
	import {
		GitBranch,
		Globe,
		Info,
		Mail,
		RefreshCw,
		Server,
		ShieldCheck
	} from 'lucide-svelte';
	import { adminApi, ApiError } from '$lib/api';
	import type { AdminSettings } from '$lib/types/api';
	import PageHero from '$lib/components/PageHero.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import * as Alert from '$lib/components/ui/alert';
	import { toast } from '$lib/components/ui/sonner';

	let settings = $state<AdminSettings | null>(null);
	let loading = $state(true);
	let refreshing = $state(false);
	let errorMessage = $state('');

	async function loadSettings(manual = false) {
		if (manual) refreshing = true;
		else loading = true;
		errorMessage = '';
		try {
			settings = await adminApi.getAdminSettings();
			if (manual) toast.success('Status konfigurasi server diperbarui.');
		} catch (err) {
			const msg =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat konfigurasi server.';
			errorMessage = msg;
			if (manual) toast.error(msg);
		} finally {
			loading = false;
			refreshing = false;
		}
	}

	onMount(() => {
		loadSettings(false);
	});
</script>

<svelte:head>
	<title>Pengaturan & Status config.rs — Admin High School DxD API</title>
</svelte:head>

<div class="space-y-6">
	<PageHero
		eyebrow="Admin / Konfigurasi Runtime"
		title="Pengaturan &"
		accentTitle="Status config.rs"
		subtitle="Inspeksi konfigurasi runtime aktual yang sedang aktif pada server Axum (read-only)."
		image="/images/admin-hero-rias.png"
	>
		{#snippet actions()}
			<Button
				variant="outline"
				size="sm"
				onclick={() => loadSettings(true)}
				disabled={loading || refreshing}
			>
				<RefreshCw class="size-3.5 {refreshing ? 'animate-spin' : ''}" />
				Refresh Status
			</Button>
		{/snippet}
	</PageHero>

	<Alert.Root variant="info">
		<Info class="size-4" />
		<Alert.Title>Konfigurasi Berbasis Environment (Read-Only)</Alert.Title>
		<Alert.Description>
			Seluruh nilai di bawah ini dibaca langsung dari <code>GET /api/admin/settings</code> sesuai variabel
			lingkungan (<code>.env</code>) dan <code>backend/src/config.rs</code>. Untuk mengubah konfigurasi,
			perbarui berkas <code>.env</code> lalu restart layanan server Axum.
		</Alert.Description>
	</Alert.Root>

	{#if loading && !settings}
		<LoadingState variant="cards" count={4} />
	{:else if errorMessage && !settings}
		<ErrorState message={errorMessage} onRetry={() => loadSettings(false)} />
	{:else if settings}
		<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
			<!-- 1. Konfigurasi Server -->
			<section class="dxd-card rounded-2xl p-5 space-y-4">
				<div class="flex items-center justify-between gap-2 border-b border-[#ff2b5e]/16 pb-3">
					<div class="flex items-center gap-2.5">
						<div class="flex size-9 items-center justify-center rounded-xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e]">
							<Server class="size-4" />
						</div>
						<div>
							<h2 class="text-sm font-bold text-white">Konfigurasi Server</h2>
							<p class="text-[11px] text-[#9b808b]">Identitas layanan, alamat bind, dan path berkas</p>
						</div>
					</div>
					{#if settings.app_env}
						<Badge variant={settings.app_env === 'production' ? 'success' : 'warning'}>
							{settings.app_env}
						</Badge>
					{/if}
				</div>

				<dl class="space-y-3 text-xs">
					<div class="flex flex-col gap-1 rounded-xl border border-white/8 bg-[#12050a]/80 p-3 sm:flex-row sm:items-center sm:justify-between">
						<dt class="text-[#9b808b]">Service Name</dt>
						<dd class="font-mono font-semibold text-white">{settings.service_name}</dd>
					</div>

					<div class="flex flex-col gap-1 rounded-xl border border-white/8 bg-[#12050a]/80 p-3 sm:flex-row sm:items-center sm:justify-between">
						<dt class="text-[#9b808b]">Bind Host : Port</dt>
						<dd class="font-mono font-semibold text-[#fda4af]">{settings.host}:{settings.port}</dd>
					</div>

					<div class="flex flex-col gap-1 rounded-xl border border-white/8 bg-[#12050a]/80 p-3 sm:flex-row sm:items-center sm:justify-between">
						<dt class="text-[#9b808b]">Environment (<code class="font-mono text-[#e2ced6]">APP_ENV</code>)</dt>
						<dd class="font-mono font-semibold text-white">{settings.app_env || 'development'}</dd>
					</div>

					<div class="space-y-1 rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<dt class="text-[#9b808b]">Database SQLite (<code class="font-mono text-[#e2ced6]">DATABASE_PATH</code>)</dt>
						<dd class="break-all font-mono text-[11px] text-[#e2ced6]">{settings.database_path}</dd>
					</div>

					{#if settings.frontend_dist}
						<div class="space-y-1 rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
							<dt class="text-[#9b808b]">Frontend Dist (<code class="font-mono text-[#e2ced6]">FRONTEND_DIST</code>)</dt>
							<dd class="break-all font-mono text-[11px] text-[#e2ced6]">{settings.frontend_dist}</dd>
						</div>
					{/if}
				</dl>
			</section>

			<!-- 2. Keamanan & CORS -->
			<section class="dxd-card rounded-2xl p-5 space-y-4">
				<div class="flex items-center justify-between gap-2 border-b border-[#ff2b5e]/16 pb-3">
					<div class="flex items-center gap-2.5">
						<div class="flex size-9 items-center justify-center rounded-xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e]">
							<ShieldCheck class="size-4" />
						</div>
						<div>
							<h2 class="text-sm font-bold text-white">Keamanan & CORS</h2>
							<p class="text-[11px] text-[#9b808b]">Atribut cookie sesi dan daftar origin terizinkan</p>
						</div>
					</div>
				</div>

				<div class="space-y-3 text-xs">
					<div class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<div>
							<p class="font-medium text-white">Cookie Sesi (<code class="font-mono text-[#fda4af]">dxd_session</code>)</p>
							<p class="text-[11px] text-[#8f727e]">Flag <code class="font-mono">HttpOnly; SameSite=Lax</code> + opsi <code class="font-mono">Secure</code></p>
						</div>
						<StatusBadge
							status={settings.cookie_secure ? 'active' : 'draft'}
							label={settings.cookie_secure ? 'COOKIE_SECURE = true' : 'COOKIE_SECURE = false'}
							dot={true}
						/>
					</div>

					<div class="space-y-2 rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<div class="flex items-center gap-1.5 text-[#9b808b]">
							<Globe class="size-3.5 text-[#ff2b5e]" />
							<span>CORS Allowed Origins (<code class="font-mono text-[#e2ced6]">CORS_ALLOWED_ORIGINS</code>)</span>
						</div>
						{#if settings.cors_allowed_origins && settings.cors_allowed_origins.length > 0}
							<div class="flex flex-wrap gap-1.5 pt-1">
								{#each settings.cors_allowed_origins as origin (origin)}
									<span
										class="break-all rounded-md border border-[#ff2b5e]/25 bg-[#1b0811] px-2.5 py-1 font-mono text-[11px] text-[#f3e4ea]"
									>
										{origin}
									</span>
								{/each}
							</div>
						{:else}
							<p class="text-[11px] text-[#8f727e]">Tidak ada origin eksternal tercantum (same-origin saja).</p>
						{/if}
					</div>
				</div>
			</section>

			<!-- 3. Verifikasi OTP & SMTP -->
			<section class="dxd-card rounded-2xl p-5 space-y-4">
				<div class="flex items-center justify-between gap-2 border-b border-[#ff2b5e]/16 pb-3">
					<div class="flex items-center gap-2.5">
						<div class="flex size-9 items-center justify-center rounded-xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e]">
							<Mail class="size-4" />
						</div>
						<div>
							<h2 class="text-sm font-bold text-white">Verifikasi OTP & SMTP</h2>
							<p class="text-[11px] text-[#9b808b]">Pengiriman email OTP & reset kata sandi</p>
						</div>
					</div>
					<StatusBadge
						status={settings.otp_enabled ? 'active' : 'draft'}
						label={settings.otp_enabled ? 'OTP Aktif' : 'OTP Nonaktif'}
						dot={true}
					/>
				</div>

				{#if settings.smtp.configured}
					<dl class="space-y-2.5 text-xs">
						<div class="flex items-center justify-between gap-2 rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
							<dt class="text-[#9b808b]">Status SMTP</dt>
							<dd><StatusBadge status="active" label="Terkonfigurasi" dot={true} /></dd>
						</div>
						<div class="flex flex-col gap-1 rounded-xl border border-white/8 bg-[#12050a]/80 p-3 sm:flex-row sm:items-center sm:justify-between">
							<dt class="text-[#9b808b]">SMTP Host : Port</dt>
							<dd class="font-mono font-semibold text-white">
								{settings.smtp.host}:{settings.smtp.port}
							</dd>
						</div>
						<div class="flex flex-col gap-1 rounded-xl border border-white/8 bg-[#12050a]/80 p-3 sm:flex-row sm:items-center sm:justify-between">
							<dt class="text-[#9b808b]">Pengirim (<code class="font-mono text-[#e2ced6]">SMTP_FROM</code>)</dt>
							<dd class="break-all font-mono text-[#fda4af]">{settings.smtp.from_email || '—'}</dd>
						</div>
					</dl>
				{:else}
					<Alert.Root variant="warning">
						<Mail class="size-4" />
						<Alert.Title>SMTP Belum Dikonfigurasi</Alert.Title>
						<Alert.Description>
							Variabel <code>SMTP_*</code> belum diatur di <code>.env</code> / <code>config.rs</code>.
							Verifikasi OTP dinonaktifkan secara default sehingga registrasi pengguna langsung aktif tanpa kode email.
						</Alert.Description>
					</Alert.Root>
				{/if}
			</section>

			<!-- 4. GitHub OAuth Login -->
			<section class="dxd-card rounded-2xl p-5 space-y-4">
				<div class="flex items-center justify-between gap-2 border-b border-[#ff2b5e]/16 pb-3">
					<div class="flex items-center gap-2.5">
						<div class="flex size-9 items-center justify-center rounded-xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e]">
							<GitBranch class="size-4" />
						</div>
						<div>
							<h2 class="text-sm font-bold text-white">GitHub OAuth Login</h2>
							<p class="text-[11px] text-[#9b808b]">Integrasi masuk cepat menggunakan akun GitHub</p>
						</div>
					</div>
					<StatusBadge
						status={settings.github_oauth.configured ? 'active' : 'draft'}
						label={settings.github_oauth.configured ? 'Terkonfigurasi' : 'Belum Diatur'}
						dot={true}
					/>
				</div>

				{#if settings.github_oauth.configured}
					<dl class="space-y-2.5 text-xs">
						<div class="flex items-center justify-between gap-2 rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
							<dt class="text-[#9b808b]">Client ID (<code class="font-mono text-[#e2ced6]">GITHUB_CLIENT_ID</code>)</dt>
							<dd>
								<Badge variant={settings.github_oauth.client_id_set ? 'success' : 'warning'}>
									{settings.github_oauth.client_id_set ? 'Terisi' : 'Kosong'}
								</Badge>
							</dd>
						</div>
						<div class="space-y-1 rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
							<dt class="text-[#9b808b]">Redirect URI</dt>
							<dd class="break-all font-mono text-[11px] text-[#fda4af]">
								{settings.github_oauth.redirect_uri || '—'}
							</dd>
						</div>
					</dl>
				{:else}
					<Alert.Root variant="warning">
						<GitBranch class="size-4" />
						<Alert.Title>GitHub OAuth Belum Dikonfigurasi</Alert.Title>
						<Alert.Description>
							<code>GITHUB_CLIENT_ID</code> dan <code>GITHUB_CLIENT_SECRET</code> belum diisi pada server.
							Tombol Login GitHub di halaman autentikasi akan menampilkan peringatan konfigurasi.
						</Alert.Description>
					</Alert.Root>
				{/if}
			</section>
		</div>
	{/if}
</div>
