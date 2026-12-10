<script lang="ts">
	import { onMount } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		AlertTriangle,
		ArrowLeft,
		ArrowRight,
		CheckCircle2,
		Code2,
		Eye,
		EyeOff,
		Info,
		Loader2,
		Lock,
		Mail,
		ShieldCheck,
		User,
		UserPlus,
		Zap
	} from 'lucide-svelte';
	import { authApi, ApiError } from '$lib/api';
	import { session } from '$lib/stores/session.svelte';
	import type { AuthConfig } from '$lib/types/api';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import * as Alert from '$lib/components/ui/alert';
	import * as Dialog from '$lib/components/ui/dialog';
	import { toast } from '$lib/components/ui/sonner';

	interface Props {
		mode: 'login' | 'register';
	}

	let { mode }: Props = $props();

	let authConfig = $state<AuthConfig | null>(null);
	let loadingConfig = $state(true);

	// Login state
	let identifier = $state('');
	let loginPassword = $state('');
	let rememberMe = $state(true);
	let showLoginPassword = $state(false);
	let submittingLogin = $state(false);

	// Register state
	let regUsername = $state('');
	let regDisplayName = $state('');
	let regEmail = $state('');
	let regPassword = $state('');
	let regConfirm = $state('');
	let showRegPassword = $state(false);
	let submittingRegister = $state(false);

	// Shared alert banner
	let alertState = $state<{
		type: 'destructive' | 'warning' | 'success' | 'info';
		message: string;
	} | null>(null);

	// GitHub OAuth config dialog
	let githubDialogOpen = $state(false);
	let githubDialogMessage = $state('');
	let checkingGithub = $state(false);

	// Forgot password dialog
	let forgotDialogOpen = $state(false);
	let forgotEmail = $state('');
	let forgotSubmitting = $state(false);
	let forgotResult = $state<{
		ok: boolean;
		message: string;
		smtpMissing?: boolean;
	} | null>(null);

	function safeNextPath(): string | null {
		const raw = page.url.searchParams.get('next');
		if (!raw) return null;
		const trimmed = raw.trim();
		if (!trimmed.startsWith('/') || trimmed.startsWith('//')) return null;
		return trimmed;
	}

	$effect(() => {
		if (session.initialized && session.isAuthenticated) {
			const next = safeNextPath();
			goto(next ?? (session.isAdmin ? '/admin' : '/docs'), { replaceState: true });
		}
	});

	$effect(() => {
		// Clear form alerts when switching between /login and /register
		void mode;
		alertState = null;
	});

	onMount(async () => {
		try {
			authConfig = await authApi.getAuthConfig();
		} catch {
			authConfig = null;
		} finally {
			loadingConfig = false;
		}
	});

	const githubConfigured = $derived(
		Boolean(authConfig?.github_oauth?.configured ?? authConfig?.github_configured)
	);

	async function handleLoginSubmit(e: SubmitEvent) {
		e.preventDefault();
		alertState = null;

		const cleanIdentifier = identifier.trim();
		if (!cleanIdentifier || !loginPassword) {
			alertState = {
				type: 'destructive',
				message: 'Masukkan username/email dan password Anda.'
			};
			return;
		}

		submittingLogin = true;
		try {
			const res = await authApi.login({
				identifier: cleanIdentifier,
				password: loginPassword,
				remember_me: rememberMe
			});
			await session.refreshSession();
			const msg = res.message || 'Login berhasil! Mengalihkan...';
			alertState = { type: 'success', message: msg };
			toast.success(msg);
			const target = safeNextPath() || res.redirect || '/docs';
			await goto(target, { replaceState: true });
		} catch (err) {
			const message =
				err instanceof ApiError
					? err.message
					: 'Terjadi kesalahan saat masuk. Silakan coba lagi.';
			alertState = { type: 'destructive', message };
		} finally {
			submittingLogin = false;
		}
	}

	async function handleRegisterSubmit(e: SubmitEvent) {
		e.preventDefault();
		alertState = null;

		const username = regUsername.trim();
		const email = regEmail.trim();
		const displayName = regDisplayName.trim();

		if (username.length < 3) {
			alertState = {
				type: 'destructive',
				message: 'Username minimal terdiri dari 3 karakter.'
			};
			return;
		}
		if (!email.includes('@')) {
			alertState = {
				type: 'destructive',
				message: 'Masukkan alamat email yang valid.'
			};
			return;
		}
		if (regPassword.length < 6) {
			alertState = {
				type: 'destructive',
				message: 'Password minimal terdiri dari 6 karakter.'
			};
			return;
		}
		if (regPassword !== regConfirm) {
			alertState = {
				type: 'destructive',
				message: 'Konfirmasi password tidak cocok.'
			};
			return;
		}

		submittingRegister = true;
		try {
			const res = await authApi.register({
				username,
				email,
				password: regPassword,
				display_name: displayName || undefined
			});
			await session.refreshSession();
			const msg = res.message || 'Registrasi berhasil! Mengalihkan ke Dashboard...';
			alertState = { type: 'success', message: msg };
			toast.success(msg);
			const target = safeNextPath() || '/docs';
			await goto(target, { replaceState: true });
		} catch (err) {
			const message =
				err instanceof ApiError
					? err.message
					: 'Registrasi gagal. Periksa kembali data yang Anda masukkan.';
			alertState = { type: 'destructive', message };
		} finally {
			submittingRegister = false;
		}
	}

	async function handleGithubLogin() {
		alertState = null;
		if (authConfig && !githubConfigured) {
			githubDialogMessage =
				'Login dengan GitHub belum aktif! Variabel GITHUB_CLIENT_ID dan GITHUB_CLIENT_SECRET belum diatur di backend/src/config.rs atau file .env.';
			githubDialogOpen = true;
			return;
		}

		checkingGithub = true;
		try {
			const res = await authApi.getGithubAuth();
			if (!res.configured || !res.authorize_url) {
				githubDialogMessage =
					res.message ||
					'Login dengan GitHub belum aktif! Atur GITHUB_CLIENT_ID dan GITHUB_CLIENT_SECRET di backend/src/config.rs atau file .env.';
				githubDialogOpen = true;
				return;
			}
			window.location.href = res.authorize_url;
		} catch (err) {
			alertState = {
				type: 'destructive',
				message:
					err instanceof ApiError
						? err.message
						: 'Gagal memeriksa status konfigurasi GitHub OAuth.'
			};
		} finally {
			checkingGithub = false;
		}
	}

	function openForgotDialog() {
		forgotResult = null;
		forgotEmail = identifier.includes('@') ? identifier.trim() : '';
		forgotDialogOpen = true;
	}

	async function handleForgotSubmit(e: SubmitEvent) {
		e.preventDefault();
		forgotResult = null;
		const email = forgotEmail.trim();
		if (!email) {
			forgotResult = {
				ok: false,
				message: 'Masukkan alamat email akun Anda terlebih dahulu.'
			};
			return;
		}

		forgotSubmitting = true;
		try {
			const res = await authApi.forgotPassword({ email });
			forgotResult = {
				ok: res.success,
				message: res.message,
				smtpMissing: res.smtp_configured === false
			};
			if (res.success) {
				toast.success(res.message);
			}
		} catch (err) {
			forgotResult = {
				ok: false,
				message:
					err instanceof ApiError
						? err.message
						: 'Gagal memproses permintaan lupa password.'
			};
		} finally {
			forgotSubmitting = false;
		}
	}

	const nextQuery = $derived.by(() => {
		const next = safeNextPath();
		return next ? `?next=${encodeURIComponent(next)}` : '';
	});
</script>

<div
	class="relative grid min-h-screen w-full grid-cols-1 items-center overflow-x-clip bg-[#0b0306] lg:grid-cols-[1fr_446px_28px] xl:grid-cols-[1fr_446px_68px]"
>
	<!-- Full-bleed Rias + Kuoh Academy + Blood Moon backdrop -->
	<div class="pointer-events-none absolute inset-0 z-0 overflow-hidden">
		<img
			src="/images/login-bg.png"
			alt=""
			aria-hidden="true"
			class="h-full w-full object-cover object-left opacity-35 lg:opacity-90"
		/>
		<div
			class="absolute inset-0 bg-gradient-to-r from-[#0b0306]/40 via-[#0b0306]/70 to-[#0b0306] lg:from-[#0b0306]/10 lg:via-[#0b0306]/25 lg:to-[#0b0306]"
		></div>
		<div
			class="absolute inset-0 bg-gradient-to-t from-[#0b0306] via-[#0b0306]/55 to-transparent"
		></div>
	</div>

	<!-- Left Showcase Column (Desktop >= 1024px) -->
	<section
		class="relative z-10 hidden min-h-screen flex-col justify-between p-8 xl:p-11 lg:flex"
	>
		<div>
			<a href="/" class="inline-flex items-center gap-2 transition-opacity hover:opacity-90">
				<img
					src="/images/logo.png"
					alt="High School DxD"
					class="h-20 w-auto drop-shadow-[0_6px_20px_rgba(255,43,94,0.45)]"
				/>
			</a>
		</div>

		<div class="mt-auto max-w-xl pt-36">
			<p class="mb-2.5 text-xs font-bold tracking-[0.28em] text-[#ff2b5e] uppercase">
				WELCOME TO
			</p>
			<h1
				class="mb-3.5 text-4xl font-extrabold italic leading-[1.08] tracking-tight text-white drop-shadow-[0_4px_20px_rgba(0,0,0,0.75)] xl:text-5xl"
			>
				High School <span class="text-[#ff2b5e] dxd-crimson-glow">DxD</span><br />
				Web API Docs
			</h1>
			<p class="mb-7 max-w-md text-sm leading-relaxed text-[#dcc7d0]">
				Akses dokumentasi API lengkap, API Key pribadi, dan Live Playground berbasis Rust untuk
				mengintegrasikan layanan High School DxD ke dalam aplikasi Anda.
			</p>

			<div class="mb-8 grid grid-cols-3 gap-5">
				<div class="space-y-1.5">
					<Zap class="size-5 text-[#ff2b5e]" />
					<h4 class="text-sm font-bold text-[#f6e7ed]">Fast &amp; Reliable</h4>
					<p class="text-xs leading-relaxed text-[#9e838e]">
						API berbasis Rust dengan performa tinggi dan stabil
					</p>
				</div>
				<div class="space-y-1.5">
					<ShieldCheck class="size-5 text-[#ff2b5e]" />
					<h4 class="text-sm font-bold text-[#f6e7ed]">Secure</h4>
					<p class="text-xs leading-relaxed text-[#9e838e]">
						Autentikasi sesi HttpOnly &amp; manajemen token aman
					</p>
				</div>
				<div class="space-y-1.5">
					<Code2 class="size-5 text-[#ff2b5e]" />
					<h4 class="text-sm font-bold text-[#f6e7ed]">Developer Friendly</h4>
					<p class="text-xs leading-relaxed text-[#9e838e]">
						Dokumentasi endpoint lengkap dan mudah diuji
					</p>
				</div>
			</div>

			<blockquote class="text-sm italic leading-relaxed text-[#e64970]">
				“Satu dunia, satu keluarga... High School DxD!”
				<footer class="mt-1 text-xs not-italic text-[#c2395b]">— Rias Gremory</footer>
			</blockquote>
		</div>
	</section>

	<!-- Right Glass Auth Card -->
	<section class="relative z-20 mx-auto w-full max-w-[446px] px-4 py-6 sm:px-5 lg:px-0">
		<div class="mb-3 flex items-center justify-between lg:hidden">
			<a
				href="/"
				class="inline-flex items-center gap-1.5 text-xs font-semibold text-[#dac6ce] hover:text-white"
			>
				<ArrowLeft class="size-3.5 text-[#ff2b5e]" />
				Kembali ke Beranda
			</a>
		</div>

		<div
			class="rounded-2xl border border-[#ff2b5e]/36 bg-gradient-to-b from-[#13080d]/95 to-[#0d0509]/97 p-5 shadow-[0_22px_60px_rgba(0,0,0,0.75),0_0_40px_rgba(225,29,72,0.14)] backdrop-blur-md sm:p-6"
		>
			<!-- Tabs Switcher -->
			<div
				class="mb-5 grid grid-cols-2 rounded-xl border border-[#ff2b5e]/22 bg-[#0c0509]/95 p-1"
				role="tablist"
				aria-label="Mode Autentikasi"
			>
				<a
					href={`/login${nextQuery}`}
					role="tab"
					aria-selected={mode === 'login'}
					class="flex items-center justify-center gap-2 rounded-lg px-3 py-2.5 text-sm font-semibold transition-all {mode ===
					'login'
						? 'bg-gradient-to-r from-[#a6143d] to-[#c81242] text-white shadow-[0_4px_14px_rgba(225,29,72,0.38)]'
						: 'text-[#b49aa5] hover:text-white'}"
				>
					<User class="size-4" />
					<span>Login</span>
				</a>
				<a
					href={`/register${nextQuery}`}
					role="tab"
					aria-selected={mode === 'register'}
					class="flex items-center justify-center gap-2 rounded-lg px-3 py-2.5 text-sm font-semibold transition-all {mode ===
					'register'
						? 'bg-gradient-to-r from-[#a6143d] to-[#c81242] text-white shadow-[0_4px_14px_rgba(225,29,72,0.38)]'
						: 'text-[#b49aa5] hover:text-white'}"
				>
					<UserPlus class="size-4" />
					<span>Register</span>
				</a>
			</div>

			<!-- Card Header -->
			<div class="mb-2.5 flex justify-center">
				<img src="/images/logo.png" alt="High School DxD" class="h-11 w-auto" />
			</div>

			{#if mode === 'login'}
				<h2 class="text-center text-2xl font-extrabold tracking-tight text-white">
					Selamat Datang <span class="text-[#ff2b5e]">Kembali</span>
				</h2>
				<p class="mt-1 mb-4 text-center text-xs text-[#9b808b]">
					Masuk ke akun Anda untuk mengakses dokumentasi &amp; playground API.
				</p>
			{:else}
				<h2 class="text-center text-2xl font-extrabold tracking-tight text-white">
					Buat Akun <span class="text-[#ff2b5e]">Baru</span>
				</h2>
				<p class="mt-1 mb-4 text-center text-xs text-[#9b808b]">
					Daftar sekarang untuk mendapatkan API Key pribadi &amp; akses penuh.
				</p>
			{/if}

			<!-- Dynamic Server / Validation Alert -->
			{#if alertState}
				<Alert.Root variant={alertState.type} class="mb-4">
					{#if alertState.type === 'success'}
						<CheckCircle2 class="size-4" />
					{:else if alertState.type === 'warning'}
						<AlertTriangle class="size-4" />
					{:else}
						<Info class="size-4" />
					{/if}
					<Alert.Description class="text-xs leading-relaxed">
						{alertState.message}
					</Alert.Description>
				</Alert.Root>
			{/if}

			<!-- LOGIN FORM -->
			{#if mode === 'login'}
				<form onsubmit={handleLoginSubmit} class="space-y-3.5" novalidate>
					<div class="space-y-1.5">
						<Label for="login-identifier" class="sr-only">Username atau Email</Label>
						<div class="relative">
							<User
								class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-[#8f727e]"
							/>
							<Input
								id="login-identifier"
								type="text"
								bind:value={identifier}
								placeholder="Username atau Email"
								autocomplete="username"
								required
								class="h-11 pl-10"
							/>
						</div>
					</div>

					<div class="space-y-1.5">
						<Label for="login-password" class="sr-only">Password</Label>
						<div class="relative">
							<Lock
								class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-[#8f727e]"
							/>
							<Input
								id="login-password"
								type={showLoginPassword ? 'text' : 'password'}
								bind:value={loginPassword}
								placeholder="Password"
								autocomplete="current-password"
								required
								class="h-11 pr-10 pl-10"
							/>
							<button
								type="button"
								onclick={() => (showLoginPassword = !showLoginPassword)}
								aria-label={showLoginPassword ? 'Sembunyikan password' : 'Tampilkan password'}
								class="absolute top-1/2 right-2.5 inline-flex size-7 -translate-y-1/2 cursor-pointer items-center justify-center rounded-md text-[#8f727e] hover:text-white"
							>
								{#if showLoginPassword}
									<EyeOff class="size-4" />
								{:else}
									<Eye class="size-4" />
								{/if}
							</button>
						</div>
					</div>

					<div class="flex items-center justify-between gap-2 pt-0.5 text-xs">
						<label class="flex cursor-pointer items-center gap-2 text-[#d6c0c9] select-none">
							<input
								type="checkbox"
								bind:checked={rememberMe}
								class="size-4 cursor-pointer rounded accent-[#ff2b5e]"
							/>
							<span>Ingat saya</span>
						</label>
						<button
							type="button"
							onclick={openForgotDialog}
							class="cursor-pointer font-semibold text-[#ff2b5e] hover:underline"
						>
							Lupa password?
						</button>
					</div>

					<Button type="submit" class="h-11 w-full text-sm font-bold" disabled={submittingLogin}>
						{#if submittingLogin}
							<Loader2 class="size-4 animate-spin" />
							<span>Memproses...</span>
						{:else}
							<ArrowRight class="size-4" />
							<span>Login</span>
						{/if}
					</Button>
				</form>
			{:else}
				<!-- REGISTER FORM -->
				<form onsubmit={handleRegisterSubmit} class="space-y-3" novalidate>
					<!-- Live OTP Status Indicator from GET /api/auth/config -->
					{#if !loadingConfig && authConfig}
						<div
							class="flex items-start gap-2 rounded-xl border px-3 py-2 text-[11.5px] leading-snug {authConfig.otp_enabled
								? 'border-amber-500/35 bg-amber-500/12 text-amber-200'
								: 'border-emerald-500/30 bg-emerald-500/10 text-emerald-300'}"
						>
							<CheckCircle2 class="mt-0.5 size-3.5 shrink-0" />
							<span>
								{#if authConfig.otp_enabled}
									Verifikasi OTP email aktif (SMTP terkonfigurasi).
								{:else}
									Verifikasi OTP nonaktif (SMTP belum dikonfigurasi) — akun langsung aktif.
								{/if}
							</span>
						</div>
					{/if}

					<div class="relative">
						<User
							class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-[#8f727e]"
						/>
						<Input
							id="reg-username"
							type="text"
							bind:value={regUsername}
							placeholder="Username (min. 3 karakter)"
							autocomplete="username"
							minlength={3}
							required
							class="h-11 pl-10"
						/>
					</div>

					<div class="relative">
						<UserPlus
							class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-[#8f727e]"
						/>
						<Input
							id="reg-display-name"
							type="text"
							bind:value={regDisplayName}
							placeholder="Nama Tampilan (opsional)"
							autocomplete="name"
							class="h-11 pl-10"
						/>
					</div>

					<div class="relative">
						<Mail
							class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-[#8f727e]"
						/>
						<Input
							id="reg-email"
							type="email"
							bind:value={regEmail}
							placeholder="Email aktif"
							autocomplete="email"
							required
							class="h-11 pl-10"
						/>
					</div>

					<div class="relative">
						<Lock
							class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-[#8f727e]"
						/>
						<Input
							id="reg-password"
							type={showRegPassword ? 'text' : 'password'}
							bind:value={regPassword}
							placeholder="Password (min. 6 karakter)"
							autocomplete="new-password"
							minlength={6}
							required
							class="h-11 pr-10 pl-10"
						/>
						<button
							type="button"
							onclick={() => (showRegPassword = !showRegPassword)}
							aria-label={showRegPassword ? 'Sembunyikan password' : 'Tampilkan password'}
							class="absolute top-1/2 right-2.5 inline-flex size-7 -translate-y-1/2 cursor-pointer items-center justify-center rounded-md text-[#8f727e] hover:text-white"
						>
							{#if showRegPassword}
								<EyeOff class="size-4" />
							{:else}
								<Eye class="size-4" />
							{/if}
						</button>
					</div>

					<div class="relative">
						<Lock
							class="pointer-events-none absolute top-1/2 left-3.5 size-4 -translate-y-1/2 text-[#8f727e]"
						/>
						<Input
							id="reg-confirm"
							type={showRegPassword ? 'text' : 'password'}
							bind:value={regConfirm}
							placeholder="Konfirmasi Password"
							autocomplete="new-password"
							minlength={6}
							required
							class="h-11 pl-10"
						/>
					</div>

					<Button
						type="submit"
						class="mt-1 h-11 w-full text-sm font-bold"
						disabled={submittingRegister}
					>
						{#if submittingRegister}
							<Loader2 class="size-4 animate-spin" />
							<span>Mendaftarkan...</span>
						{:else}
							<ArrowRight class="size-4" />
							<span>Daftar Sekarang</span>
						{/if}
					</Button>
				</form>
			{/if}

			<!-- Divider -->
			<div class="my-4 flex items-center gap-3 text-xs text-[#876c77]">
				<div class="h-px flex-1 bg-[#ff2b5e]/20"></div>
				<span>atau</span>
				<div class="h-px flex-1 bg-[#ff2b5e]/20"></div>
			</div>

			<!-- GitHub OAuth Button -->
			<Button
				type="button"
				variant="outline"
				class="h-11 w-full border-[#ff2b5e]/42 bg-[#12080d]/90 text-sm font-semibold hover:bg-[#ff2b5e]/15"
				onclick={handleGithubLogin}
				disabled={checkingGithub}
			>
				{#if checkingGithub}
					<Loader2 class="size-4 animate-spin" />
				{:else}
					<svg class="size-4 fill-current" viewBox="0 0 24 24" aria-hidden="true">
						<path
							d="M12 2C6.477 2 2 6.484 2 12.017c0 4.425 2.865 8.18 6.839 9.504.5.092.682-.217.682-.483 0-.237-.008-.868-.013-1.703-2.782.605-3.369-1.343-3.369-1.343-.454-1.158-1.11-1.466-1.11-1.466-.908-.62.069-.608.069-.608 1.003.07 1.53 1.032 1.53 1.032.892 1.53 2.341 1.088 2.91.832.092-.647.35-1.088.636-1.338-2.22-.253-4.555-1.113-4.555-4.951 0-1.093.39-1.988 1.029-2.688-.103-.253-.446-1.272.098-2.65 0 0 .84-.27 2.75 1.026A9.564 9.564 0 0 1 12 6.844a9.59 9.59 0 0 1 2.504.337c1.909-1.296 2.747-1.027 2.747-1.027.546 1.379.202 2.398.1 2.651.64.7 1.028 1.595 1.028 2.688 0 3.848-2.339 4.695-4.566 4.943.359.309.678.92.678 1.855 0 1.338-.012 2.419-.012 2.747 0 .268.18.58.688.482A10.02 10.02 0 0 0 22 12.017C22 6.484 17.522 2 12 2z"
						/>
					</svg>
				{/if}
				<span>Login dengan GitHub</span>
			</Button>

			<!-- Card Footer Switch -->
			<p class="mt-5 text-center text-xs text-[#9b808b]">
				{#if mode === 'login'}
					Belum punya akun?
					<a href={`/register${nextQuery}`} class="ml-1 font-bold text-[#ff2b5e] hover:underline">
						Daftar sekarang ›
					</a>
				{:else}
					Sudah punya akun?
					<a href={`/login${nextQuery}`} class="ml-1 font-bold text-[#ff2b5e] hover:underline">
						Login di sini ›
					</a>
				{/if}
			</p>
		</div>
	</section>

	<!-- Far-Right Vertical Japanese Accent Strip (XL Desktop) -->
	<aside
		aria-hidden="true"
		class="pointer-events-none relative z-10 hidden h-screen flex-col items-center justify-between py-9 select-none xl:flex"
	>
		<div
			class="text-sm font-bold tracking-[0.26em] text-[#ec4871]/45 [writing-mode:vertical-rl] [text-orientation:upright]"
		>
			ハイスクールD×D
		</div>
		<img
			src="/images/bat-wings.png"
			alt=""
			class="w-10 opacity-65 drop-shadow-[0_0_8px_rgba(255,43,94,0.45)]"
		/>
		<div
			class="text-center text-[9.5px] font-semibold leading-relaxed tracking-[0.14em] text-[#ec4871]/35"
		>
			RIAS<br />GREMORY<br />—<br />QUEEN<br />OF<br />THE<br />GREMORY
		</div>
	</aside>
</div>

<!-- GitHub OAuth Unconfigured Dialog -->
<Dialog.Root bind:open={githubDialogOpen}>
	<Dialog.Content class="max-w-md">
		<Dialog.Header>
			<Dialog.Title class="flex items-center gap-2 text-rose-300">
				<AlertTriangle class="size-5 text-[#ff2b5e]" />
				<span>Konfigurasi GitHub OAuth Diperlukan</span>
			</Dialog.Title>
			<Dialog.Description>
				{githubDialogMessage}
			</Dialog.Description>
		</Dialog.Header>
		<pre
			class="overflow-x-auto whitespace-pre-wrap break-all rounded-xl border border-[#ff2b5e]/22 bg-[#0d0408] p-3.5 font-mono text-xs leading-relaxed text-[#fb7185]"
		><code># backend/src/config.rs atau .env
GITHUB_CLIENT_ID=your_client_id
GITHUB_CLIENT_SECRET=your_client_secret
GITHUB_REDIRECT_URI={typeof window !== 'undefined' ? window.location.origin : 'http://127.0.0.1:19133'}/api/auth/github/callback</code></pre>
		<Dialog.Footer>
			<Button class="w-full" onclick={() => (githubDialogOpen = false)}>Mengerti</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Forgot Password Dialog -->
<Dialog.Root bind:open={forgotDialogOpen}>
	<Dialog.Content class="max-w-md">
		<Dialog.Header>
			<Dialog.Title>Lupa Password</Dialog.Title>
			<Dialog.Description>
				Masukkan alamat email terdaftar Anda untuk memproses permintaan reset password.
			</Dialog.Description>
		</Dialog.Header>

		<form onsubmit={handleForgotSubmit} class="space-y-4">
			<div class="space-y-1.5">
				<Label for="forgot-email">Email Akun</Label>
				<Input
					id="forgot-email"
					type="email"
					bind:value={forgotEmail}
					placeholder="nama@domain.com"
					required
				/>
			</div>

			{#if forgotResult}
				<Alert.Root variant={forgotResult.ok ? 'success' : 'warning'}>
					{#if forgotResult.ok}
						<CheckCircle2 class="size-4" />
					{:else}
						<AlertTriangle class="size-4" />
					{/if}
					<Alert.Description>{forgotResult.message}</Alert.Description>
				</Alert.Root>

				{#if forgotResult.smtpMissing}
					<pre
						class="overflow-x-auto rounded-xl border border-[#ff2b5e]/22 bg-[#0d0408] p-3 font-mono text-[11px] leading-relaxed text-[#fb7185]"
					><code># backend/src/config.rs atau .env
SMTP_HOST=smtp.example.com
SMTP_PORT=587
SMTP_USERNAME=noreply@example.com
SMTP_PASSWORD=app_password
SMTP_FROM=noreply@example.com</code></pre>
				{/if}
			{/if}

			<Dialog.Footer>
				<Button
					type="button"
					variant="outline"
					onclick={() => (forgotDialogOpen = false)}
				>
					Tutup
				</Button>
				<Button type="submit" disabled={forgotSubmitting}>
					{#if forgotSubmitting}
						<Loader2 class="size-4 animate-spin" />
						<span>Mengirim...</span>
					{:else}
						<span>Kirim Permintaan</span>
					{/if}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
