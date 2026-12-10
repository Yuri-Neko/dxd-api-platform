<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Activity,
		ArrowRight,
		BarChart3,
		Calendar,
		Camera,
		Check,
		CheckCircle2,
		Clock,
		Copy,
		Eye,
		EyeOff,
		HardDrive,
		KeyRound,
		Loader2,
		Mail,
		Pencil,
		Plus,
		RefreshCw,
		Shield,
		Terminal,
		Trash2,
		User,
		Zap
	} from 'lucide-svelte';
	import StatCard from '$lib/components/StatCard.svelte';
	import MethodBadge from '$lib/components/MethodBadge.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import ProfileSparkline from '$lib/components/user/ProfileSparkline.svelte';
	import ProfileEditDialog from '$lib/components/user/ProfileEditDialog.svelte';
	import * as Card from '$lib/components/ui/card';
	import * as Tabs from '$lib/components/ui/tabs';
	import * as Table from '$lib/components/ui/table';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Badge } from '$lib/components/ui/badge';
	import { toast } from '$lib/components/ui/sonner';
	import { ApiError, keysApi, profileApi, resolveAssetUrl } from '$lib/api';
	import { session } from '$lib/stores/session.svelte';
	import {
		formatBytes,
		formatDateId,
		formatDateTimeId,
		formatNumberId,
		relativeTimeId
	} from '$lib/utils/format';
	import type { ApiKeyRecord, ProfileStatsResponse } from '$lib/types/api';

	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let profile = $state<ProfileStatsResponse | null>(null);
	let activeTab = $state<'info' | 'keys' | 'stats' | 'activity'>('info');
	let chartMode = $state<'area' | 'bar'>('area');
	let refreshing = $state(false);

	// Edit profile modal
	let editOpen = $state(false);

	// Create API Key form
	let newKeyName = $state('');
	let creatingKey = $state(false);

	// Key reveal / copy / delete state
	let revealedKeys = $state<Record<number, boolean>>({});
	let copiedKeyId = $state<number | null>(null);
	let deleteTarget = $state<ApiKeyRecord | null>(null);
	let deleteConfirmOpen = $state(false);
	let deletingKey = $state(false);

	const user = $derived(profile?.user ?? null);
	const apiKeys = $derived(profile?.api_keys ?? []);
	const dailyRequests = $derived(profile?.daily_requests ?? []);
	const recentActivities = $derived(profile?.recent_activities ?? []);

	const maxDailyCount = $derived.by(() =>
		dailyRequests.reduce((m, d) => Math.max(m, Number(d.count) || 0), 0)
	);

	function maskKey(val: string): string {
		if (val.length <= 14) return val;
		return `${val.slice(0, 10)}••••••••${val.slice(-4)}`;
	}

	function toggleReveal(id: number) {
		revealedKeys = { ...revealedKeys, [id]: !revealedKeys[id] };
	}

	async function copyKey(key: ApiKeyRecord) {
		try {
			await navigator.clipboard.writeText(key.key_value);
			copiedKeyId = key.id;
			toast.success(`API Key "${key.name}" berhasil disalin.`);
			setTimeout(() => {
				if (copiedKeyId === key.id) copiedKeyId = null;
			}, 1800);
		} catch {
			toast.error('Gagal menyalin API Key.');
		}
	}

	async function loadProfile(silent = false) {
		if (!silent) {
			loading = true;
		} else {
			refreshing = true;
		}
		loadError = null;
		try {
			profile = await profileApi.getProfile();
		} catch (err) {
			const msg =
				err instanceof ApiError ? err.message : 'Gagal memuat profil pengguna dari server.';
			if (!silent) {
				loadError = msg;
			} else {
				toast.error(msg);
			}
		} finally {
			loading = false;
			refreshing = false;
		}
	}

	async function handleCreateKey(e: SubmitEvent) {
		e.preventDefault();
		const name = newKeyName.trim() || 'App API Key';
		creatingKey = true;
		try {
			const created = await keysApi.createKey({ name });
			newKeyName = '';
			revealedKeys = { ...revealedKeys, [created.id]: true };
			toast.success(`API Key "${created.name}" berhasil dibuat.`);
			await Promise.all([loadProfile(true), session.refreshSession()]);
		} catch (err) {
			const msg = err instanceof ApiError ? err.message : 'Gagal membuat API Key baru.';
			toast.error(msg);
		} finally {
			creatingKey = false;
		}
	}

	function promptDeleteKey(key: ApiKeyRecord) {
		deleteTarget = key;
		deleteConfirmOpen = true;
	}

	async function confirmDeleteKey() {
		if (!deleteTarget) return;
		deletingKey = true;
		try {
			await keysApi.deleteKey(deleteTarget.id);
			toast.success(`API Key "${deleteTarget.name}" telah dihapus.`);
			deleteConfirmOpen = false;
			deleteTarget = null;
			await Promise.all([loadProfile(true), session.refreshSession()]);
		} catch (err) {
			const msg = err instanceof ApiError ? err.message : 'Gagal menghapus API Key.';
			toast.error(msg);
		} finally {
			deletingKey = false;
		}
	}

	onMount(() => {
		loadProfile();
	});
</script>

<svelte:head>
	<title>Profil Pengguna — High School DxD Web API</title>
</svelte:head>

<div class="space-y-6">
	<!-- Breadcrumb & Title -->
	<div class="flex flex-wrap items-end justify-between gap-3">
		<div class="min-w-0">
			<nav class="mb-1 flex items-center gap-1.5 text-xs text-[#9b808b]" aria-label="Breadcrumb">
				<a href="/docs" class="font-semibold text-[#ff2b5e] hover:underline">Dashboard</a>
				<span>/</span>
				<span class="text-[#dac6ce]">Profil</span>
			</nav>
			<h1 class="text-2xl font-extrabold tracking-tight text-white sm:text-3xl">
				Profil <span class="text-[#ff2b5e] dxd-crimson-glow">Pengguna</span>
			</h1>
			<p class="mt-1 text-xs text-[#9b808b] sm:text-sm">
				Kelola informasi akun, API Key pribadi, statistik penggunaan, dan riwayat aktivitas Anda.
			</p>
		</div>

		{#if profile}
			<Button
				variant="outline"
				size="sm"
				onclick={() => loadProfile(true)}
				disabled={refreshing}
			>
				<RefreshCw class="size-3.5 {refreshing ? 'animate-spin' : ''}" />
				<span>Muat Ulang</span>
			</Button>
		{/if}
	</div>

	{#if loading}
		<LoadingState variant="page" />
	{:else if loadError}
		<ErrorState
			title="Gagal Memuat Profil"
			message={loadError}
			onRetry={() => loadProfile(false)}
		/>
	{:else if profile && user}
		<!-- Profile Hero Card matching mockup -->
		<section
			class="relative overflow-hidden rounded-2xl border border-[#ff2b5e]/34 bg-[#12040a] p-5 shadow-[0_14px_40px_rgba(0,0,0,0.5)] sm:p-7"
		>
			<!-- Background artwork blend -->
			<div class="pointer-events-none absolute inset-0 z-0">
				<img
					src="/images/hero-rias-reach.png"
					alt="Rias Gremory Background"
					class="h-full w-full object-cover object-right opacity-45 sm:opacity-70"
				/>
				<div
					class="absolute inset-0 bg-gradient-to-r from-[#0e0307] via-[#0e0307]/88 to-[#0e0307]/25 sm:via-[#0e0307]/80 sm:to-[#0e0307]/35"
				></div>
				<div
					class="absolute inset-0 bg-gradient-to-t from-[#0e0307]/85 via-transparent to-[#ff2b5e]/10"
				></div>
			</div>

			<div
				class="relative z-10 flex flex-col gap-5 md:flex-row md:items-center md:justify-between"
			>
				<div class="flex flex-col items-start gap-4 sm:flex-row sm:items-center sm:gap-5">
					<!-- Avatar with neon crimson ring + camera button -->
					<div class="relative shrink-0">
						<img
							src={resolveAssetUrl(user.avatar_url, '/images/avatar-user.png')}
							alt={user.display_name || user.username}
							class="size-20 rounded-full border-[3px] border-[#ff2b5e] object-cover shadow-[0_0_24px_rgba(255,43,94,0.45)] sm:size-24"
						/>
						<button
							type="button"
							onclick={() => (editOpen = true)}
							aria-label="Ubah avatar profil"
							class="dxd-btn-crimson absolute right-0 bottom-0 flex size-7 cursor-pointer items-center justify-center rounded-full border-2 border-[#12040a] text-white"
						>
							<Camera class="size-3.5" />
						</button>
					</div>

					<!-- Identity Details -->
					<div class="min-w-0 space-y-1.5">
						<div class="flex flex-wrap items-center gap-2">
							<h2 class="truncate text-xl font-extrabold text-white sm:text-2xl">
								{user.display_name || user.username}
							</h2>
							{#if user.otp_verified}
								<span
									title="OTP Terverifikasi"
									class="inline-flex size-5 items-center justify-center rounded-full bg-[#ff2b5e] text-white"
								>
									<Check class="size-3" />
								</span>
							{/if}
						</div>

						<div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-xs text-[#dac6ce] sm:text-sm">
							<span class="font-mono text-[#fda4af]">@{user.username}</span>
							<span class="inline-flex items-center gap-1.5 break-all">
								<Mail class="size-3.5 shrink-0 text-[#ff2b5e]" />
								{user.email}
							</span>
						</div>

						<div class="flex flex-wrap items-center gap-2 pt-1">
							<StatusBadge
								status={user.role}
								label={user.role === 'admin' ? 'Administrator' : 'Developer'}
							/>
							<StatusBadge status={user.status} dot />
							<span
								class="inline-flex items-center gap-1 rounded-full border border-white/12 bg-[#16070d]/85 px-2.5 py-0.5 text-[11px] text-[#b99fa9]"
							>
								<Calendar class="size-3 text-[#ff2b5e]" />
								Bergabung {formatDateId(user.created_at)}
							</span>
						</div>
					</div>
				</div>

				<!-- Actions -->
				<div class="flex flex-wrap items-center gap-2.5">
					<Button onclick={() => (editOpen = true)}>
						<Pencil class="size-4" />
						<span>Edit Profil</span>
					</Button>
					{#if user.role === 'admin'}
						<Button href="/admin" variant="outline">
							<Shield class="size-4 text-[#ff2b5e]" />
							<span>Admin Panel</span>
						</Button>
					{/if}
				</div>
			</div>
		</section>

		<!-- 4 Main Tabs: Informasi | API Key | Statistik | Aktivitas -->
		<Tabs.Root bind:value={activeTab} class="space-y-5">
			<div class="overflow-x-auto pb-1">
				<Tabs.List class="w-full min-w-max sm:w-fit">
					<Tabs.Trigger value="info">
						<User class="size-3.5" />
						<span>Informasi</span>
					</Tabs.Trigger>
					<Tabs.Trigger value="keys">
						<KeyRound class="size-3.5" />
						<span>API Key</span>
						<span class="rounded-full bg-white/15 px-1.5 py-0.2 text-[10px]">
							{apiKeys.length}
						</span>
					</Tabs.Trigger>
					<Tabs.Trigger value="stats">
						<BarChart3 class="size-3.5" />
						<span>Statistik</span>
					</Tabs.Trigger>
					<Tabs.Trigger value="activity">
						<Clock class="size-3.5" />
						<span>Aktivitas</span>
						<span class="rounded-full bg-white/15 px-1.5 py-0.2 text-[10px]">
							{recentActivities.length}
						</span>
					</Tabs.Trigger>
				</Tabs.List>
			</div>

			<!-- TAB 1: INFORMASI -->
			<Tabs.Content value="info" class="space-y-5">
				<div class="grid grid-cols-1 gap-5 lg:grid-cols-12">
					<!-- Left Column: Account Details + Developer Access Card -->
					<div class="space-y-5 lg:col-span-5">
						<Card.Root>
							<Card.Header class="border-b border-[#ff2b5e]/14 pb-3.5">
								<Card.Title class="flex items-center gap-2 text-base">
									<User class="size-4 text-[#ff2b5e]" />
									<span>Informasi Akun</span>
								</Card.Title>
							</Card.Header>
							<Card.Content class="divide-y divide-[#ff2b5e]/12 pt-2 text-xs sm:text-sm">
								<div class="flex items-center justify-between gap-3 py-3">
									<span class="text-[#9b808b]">Username</span>
									<span class="font-mono font-semibold text-white">@{user.username}</span>
								</div>
								<div class="flex items-center justify-between gap-3 py-3">
									<span class="text-[#9b808b]">Nama Tampilan</span>
									<span class="truncate font-semibold text-white">
										{user.display_name || user.username}
									</span>
								</div>
								<div class="flex items-center justify-between gap-3 py-3">
									<span class="text-[#9b808b]">Email</span>
									<span class="break-all text-right font-medium text-[#f3e4ea]">
										{user.email}
									</span>
								</div>
								<div class="flex items-center justify-between gap-3 py-3">
									<span class="text-[#9b808b]">Role</span>
									<StatusBadge
										status={user.role}
										label={user.role === 'admin' ? 'Administrator' : 'Developer'}
									/>
								</div>
								<div class="flex items-center justify-between gap-3 py-3">
									<span class="text-[#9b808b]">Status Akun</span>
									<StatusBadge status={user.status} dot />
								</div>
								<div class="flex items-center justify-between gap-3 py-3">
									<span class="text-[#9b808b]">Verifikasi OTP</span>
									{#if user.otp_verified}
										<Badge variant="success">
											<CheckCircle2 class="size-3" />
											Terverifikasi
										</Badge>
									{:else}
										<Badge variant="secondary">Belum Aktif</Badge>
									{/if}
								</div>
								<div class="flex items-center justify-between gap-3 py-3">
									<span class="text-[#9b808b]">Bergabung Sejak</span>
									<span class="font-medium text-[#f3e4ea]">
										{formatDateId(user.created_at, { longMonth: true })}
									</span>
								</div>
								<div class="flex items-center justify-between gap-3 py-3">
									<span class="text-[#9b808b]">Login Terakhir</span>
									<span class="text-right font-medium text-[#f3e4ea]">
										{#if user.last_login}
											<span title={formatDateTimeId(user.last_login)}>
												{relativeTimeId(user.last_login)}
											</span>
										{:else}
											Sesi aktif saat ini
										{/if}
									</span>
								</div>
							</Card.Content>
						</Card.Root>

						<!-- Developer Access Card with Akeno Artwork -->
						<div
							class="dxd-card relative overflow-hidden rounded-2xl p-5"
						>
							<div class="relative z-10 max-w-[72%] space-y-2.5 sm:max-w-[68%]">
								<Badge>Akses Developer</Badge>
								<h3 class="text-base font-extrabold text-white">
									Kelola API Key &amp; Uji Endpoint
								</h3>
								<p class="text-xs leading-relaxed text-[#b99fa9]">
									Buat API Key untuk otorisasi Bearer token atau langsung kirim request HTTP
									real-time melalui API Playground.
								</p>
								<div class="flex flex-wrap gap-2 pt-1">
									<Button size="sm" onclick={() => (activeTab = 'keys')}>
										<KeyRound class="size-3.5" />
										<span>Kelola API Key</span>
									</Button>
									<Button href="/playground" variant="outline" size="sm">
										<Terminal class="size-3.5" />
										<span>Playground</span>
									</Button>
								</div>
							</div>
							<img
								src="/images/akeno-sidebar.png"
								alt="Akeno Himejima"
								class="pointer-events-none absolute -right-2 bottom-0 h-40 w-auto object-contain opacity-65 sm:h-44 sm:opacity-90"
							/>
						</div>
					</div>

					<!-- Right Column: Usage Summary + Sparkline + Recent Activities Preview -->
					<div class="space-y-5 lg:col-span-7">
						<Card.Root>
							<Card.Header class="border-b border-[#ff2b5e]/14 pb-3.5">
								<div class="flex flex-wrap items-center justify-between gap-2">
									<Card.Title class="flex items-center gap-2 text-base">
										<BarChart3 class="size-4 text-[#ff2b5e]" />
										<span>Ringkasan Penggunaan</span>
									</Card.Title>
									<span class="text-xs text-[#9b808b]">7 Hari Terakhir</span>
								</div>
							</Card.Header>
							<Card.Content class="space-y-4 pt-4">
								<div class="grid grid-cols-1 gap-3 sm:grid-cols-3">
									<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3.5">
										<p class="text-[11px] font-medium text-[#9b808b]">Total Request</p>
										<p class="mt-1 text-xl font-extrabold text-white">
											{formatNumberId(profile.total_requests)}
										</p>
									</div>
									<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3.5">
										<p class="text-[11px] font-medium text-[#9b808b]">Total Traffic</p>
										<p class="mt-1 text-xl font-extrabold text-white">
											{profile.total_traffic_human}
										</p>
									</div>
									<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3.5">
										<p class="text-[11px] font-medium text-[#9b808b]">Uptime Server</p>
										<p class="mt-1 truncate text-base font-extrabold text-emerald-400">
											{profile.server_uptime}
										</p>
									</div>
								</div>

								<ProfileSparkline points={dailyRequests} mode="area" height={150} />
							</Card.Content>
						</Card.Root>

						<!-- Recent Activities Preview -->
						<Card.Root>
							<Card.Header class="border-b border-[#ff2b5e]/14 pb-3.5">
								<div class="flex items-center justify-between gap-2">
									<Card.Title class="flex items-center gap-2 text-base">
										<Clock class="size-4 text-[#ff2b5e]" />
										<span>Aktivitas Terbaru</span>
									</Card.Title>
									<Button
										variant="ghost"
										size="sm"
										class="text-[#fda4af]"
										onclick={() => (activeTab = 'activity')}
									>
										<span>Lihat Semua</span>
										<ArrowRight class="size-3.5" />
									</Button>
								</div>
							</Card.Header>
							<Card.Content class="pt-4">
								{#if recentActivities.length === 0}
									<EmptyState
										icon={Activity}
										title="Belum Ada Aktivitas Request"
										description="Request API yang menggunakan sesi atau API Key Anda akan tercatat otomatis di sini."
										class="py-8"
									/>
								{:else}
									<div class="space-y-2">
										{#each recentActivities.slice(0, 5) as act (act.id)}
											<div
												class="flex flex-wrap items-center justify-between gap-2 rounded-xl border border-white/8 bg-[#11050a]/85 px-3 py-2.5 text-xs"
											>
												<div class="flex min-w-0 flex-1 items-center gap-2.5">
													<MethodBadge method={act.method} size="sm" />
													<code class="min-w-0 flex-1 truncate font-mono text-[#f3e4ea]">
														{act.endpoint}
													</code>
												</div>
												<div class="flex shrink-0 items-center gap-2.5">
													<StatusBadge status={act.status_code} />
													<span class="font-mono text-[11px] text-[#9b808b]">
														{act.duration_ms} ms
													</span>
													<span class="hidden text-[11px] text-[#7c646e] sm:inline">
														{relativeTimeId(act.timestamp)}
													</span>
												</div>
											</div>
										{/each}
									</div>
								{/if}
							</Card.Content>
						</Card.Root>
					</div>
				</div>
			</Tabs.Content>

			<!-- TAB 2: API KEY -->
			<Tabs.Content value="keys" class="space-y-5">
				<Card.Root>
					<Card.Header class="border-b border-[#ff2b5e]/16 pb-4">
						<div class="flex flex-col gap-3 md:flex-row md:items-center md:justify-between">
							<div>
								<Card.Title class="flex items-center gap-2 text-base">
									<KeyRound class="size-4 text-[#ff2b5e]" />
									<span>Kelola API Key Pribadi</span>
								</Card.Title>
								<Card.Description>
									Kirim lewat <code class="font-mono text-[#fda4af]">Authorization: Bearer &lt;API_KEY&gt;</code>, <code class="font-mono text-[#fda4af]">x-api-key</code>, atau <code class="font-mono text-[#fda4af]">?apikey=...</code>. Batas standar: <strong>1.000 request/hari</strong> (reset 00:00 WIB, tidak terakumulasi; Admin unlimited).
								</Card.Description>
							</div>

							<form
								onsubmit={handleCreateKey}
								class="flex w-full flex-col gap-2 sm:flex-row md:w-auto"
							>
								<Input
									bind:value={newKeyName}
									placeholder="Nama API Key (mis. Bot Discord)"
									class="sm:w-60"
									disabled={creatingKey}
								/>
								<Button type="submit" disabled={creatingKey} class="shrink-0">
									{#if creatingKey}
										<Loader2 class="size-4 animate-spin" />
										<span>Membuat...</span>
									{:else}
										<Plus class="size-4" />
										<span>Buat API Key</span>
									{/if}
								</Button>
							</form>
						</div>
					</Card.Header>

					<Card.Content class="pt-5">
						{#if apiKeys.length === 0}
							<EmptyState
								icon={KeyRound}
								title="Belum Ada API Key"
								description="Buat API Key pertama Anda menggunakan formulir di atas agar dapat melacak request dan menguji endpoint terautentikasi."
							/>
						{:else}
							<!-- Mobile Card View (< md) -->
							<div class="space-y-3 md:hidden">
								{#each apiKeys as key (key.id)}
									{@const revealed = Boolean(revealedKeys[key.id])}
									{@const dailyPct = key.daily_limit ? Math.min(100, Math.round((key.daily_requests_count / key.daily_limit) * 100)) : 0}
									<div class="rounded-xl border border-[#ff2b5e]/22 bg-[#11050a]/90 p-4 space-y-3">
										<div class="flex items-start justify-between gap-2">
											<div class="min-w-0">
												<p class="truncate text-sm font-bold text-white">{key.name}</p>
												<p class="mt-0.5 text-[11px] text-[#9b808b]">
													Dibuat {formatDateId(key.created_at)}
												</p>
											</div>
											<StatusBadge status={key.status} />
										</div>

										<div class="rounded-lg border border-white/10 bg-[#0d0408] p-2.5">
											<code class="block break-all font-mono text-xs text-[#fda4af]">
												{revealed ? key.key_value : maskKey(key.key_value)}
											</code>
										</div>

										<!-- Daily Quota Status -->
										<div class="space-y-1.5 rounded-lg border border-white/8 bg-[#16080f] p-2.5 text-[11px]">
											<div class="flex items-center justify-between gap-2">
												<span class="text-[#9b808b]">Kuota Hari Ini</span>
												{#if key.is_unlimited}
													<span class="font-semibold text-emerald-400">∞ Unlimited (Admin)</span>
												{:else}
													<span class="font-mono font-semibold text-white">
														{formatNumberId(key.daily_requests_count)} / {formatNumberId(key.daily_limit ?? 1000)}
													</span>
												{/if}
											</div>
											{#if !key.is_unlimited}
												<div class="h-1.5 w-full overflow-hidden rounded-full bg-white/10">
													<div
														class="h-full rounded-full transition-all {dailyPct >= 90 ? 'bg-rose-500' : 'bg-[#ff2b5e]'}"
														style:width="{dailyPct}%"
													></div>
												</div>
												<p class="text-[10px] text-[#7c646e]">
													Sisa {formatNumberId(key.daily_remaining ?? 0)} request • Reset 00:00 WIB
												</p>
											{:else}
												<p class="text-[10px] text-[#7c646e]">
													Terpakai hari ini: {formatNumberId(key.daily_requests_count)} request
												</p>
											{/if}
										</div>

										<div class="flex flex-wrap items-center justify-between gap-2 text-[11px] text-[#9b808b]">
											<span>Total hits: <strong class="text-white">{formatNumberId(key.requests_count)}</strong></span>
											<span>
												Terakhir dipakai:
												<strong class="text-[#dac6ce]">
													{key.last_used_at ? relativeTimeId(key.last_used_at) : 'Belum pernah'}
												</strong>
											</span>
										</div>

										<div class="flex flex-wrap items-center gap-2 pt-1">
											<Button
												variant="outline"
												size="sm"
												onclick={() => toggleReveal(key.id)}
											>
												{#if revealed}
													<EyeOff class="size-3.5" />
													<span>Sembunyikan</span>
												{:else}
													<Eye class="size-3.5" />
													<span>Tampilkan</span>
												{/if}
											</Button>
											<Button variant="outline" size="sm" onclick={() => copyKey(key)}>
												{#if copiedKeyId === key.id}
													<Check class="size-3.5 text-emerald-400" />
													<span>Tersalin</span>
												{:else}
													<Copy class="size-3.5" />
													<span>Salin</span>
												{/if}
											</Button>
											<Button
												variant="destructive"
												size="sm"
												onclick={() => promptDeleteKey(key)}
											>
												<Trash2 class="size-3.5" />
												<span>Hapus</span>
											</Button>
										</div>
									</div>
								{/each}
							</div>

							<!-- Desktop Table View (>= md) -->
							<div class="hidden overflow-hidden rounded-xl border border-[#ff2b5e]/20 bg-[#0f0509] md:block">
								<Table.Root>
									<Table.Header>
										<Table.Row>
											<Table.Head>Nama</Table.Head>
											<Table.Head>API Key</Table.Head>
											<Table.Head>Kuota Harian</Table.Head>
											<Table.Head>Total Hits</Table.Head>
											<Table.Head>Dibuat / Dipakai</Table.Head>
											<Table.Head>Status</Table.Head>
											<Table.Head class="text-right">Aksi</Table.Head>
										</Table.Row>
									</Table.Header>
									<Table.Body>
										{#each apiKeys as key (key.id)}
											{@const revealed = Boolean(revealedKeys[key.id])}
											{@const dailyPct = key.daily_limit ? Math.min(100, Math.round((key.daily_requests_count / key.daily_limit) * 100)) : 0}
											<Table.Row>
												<Table.Cell class="font-semibold text-white">
													{key.name}
												</Table.Cell>
												<Table.Cell class="max-w-[240px]">
													<code class="break-all font-mono text-xs text-[#fda4af]">
														{revealed ? key.key_value : maskKey(key.key_value)}
													</code>
												</Table.Cell>
												<Table.Cell class="min-w-[150px]">
													{#if key.is_unlimited}
														<span class="inline-flex items-center rounded-full border border-emerald-500/35 bg-emerald-500/12 px-2 py-0.5 text-[11px] font-semibold text-emerald-400">
															∞ Unlimited
														</span>
														<div class="mt-0.5 text-[10px] text-[#7c646e]">
															Hari ini: {formatNumberId(key.daily_requests_count)}
														</div>
													{:else}
														<div class="font-mono text-xs text-white">
															{formatNumberId(key.daily_requests_count)} / {formatNumberId(key.daily_limit ?? 1000)}
														</div>
														<div class="mt-1 h-1.5 w-28 overflow-hidden rounded-full bg-white/10">
															<div
																class="h-full rounded-full {dailyPct >= 90 ? 'bg-rose-500' : 'bg-[#ff2b5e]'}"
																style:width="{dailyPct}%"
															></div>
														</div>
														<div class="mt-0.5 text-[10px] text-[#7c646e]">Reset 00:00 WIB</div>
													{/if}
												</Table.Cell>
												<Table.Cell class="font-mono text-xs text-white">
													{formatNumberId(key.requests_count)}
												</Table.Cell>
												<Table.Cell class="text-xs text-[#9b808b]">
													<div>Dibuat: {formatDateId(key.created_at)}</div>
													<div class="text-[11px] text-[#7c646e]">
														Dipakai: {key.last_used_at ? relativeTimeId(key.last_used_at) : 'Belum pernah'}
													</div>
												</Table.Cell>
												<Table.Cell>
													<StatusBadge status={key.status} />
												</Table.Cell>
												<Table.Cell class="text-right">
													<div class="inline-flex items-center justify-end gap-1.5">
														<Button
															variant="ghost"
															size="icon"
															class="size-8"
															onclick={() => toggleReveal(key.id)}
															title={revealed ? 'Sembunyikan' : 'Tampilkan'}
															aria-label={revealed ? 'Sembunyikan API Key' : 'Tampilkan API Key'}
														>
															{#if revealed}
																<EyeOff class="size-3.5" />
															{:else}
																<Eye class="size-3.5" />
															{/if}
														</Button>
														<Button
															variant="outline"
															size="sm"
															onclick={() => copyKey(key)}
														>
															{#if copiedKeyId === key.id}
																<Check class="size-3.5 text-emerald-400" />
																<span>Tersalin</span>
															{:else}
																<Copy class="size-3.5" />
																<span>Salin</span>
															{/if}
														</Button>
														<Button
															variant="ghost"
															size="icon"
															class="size-8 text-rose-300 hover:bg-rose-500/20 hover:text-rose-200"
															onclick={() => promptDeleteKey(key)}
															title="Hapus API Key"
															aria-label="Hapus API Key"
														>
															<Trash2 class="size-3.5" />
														</Button>
													</div>
												</Table.Cell>
											</Table.Row>
										{/each}
									</Table.Body>
								</Table.Root>
							</div>
						{/if}
					</Card.Content>
				</Card.Root>
			</Tabs.Content>

			<!-- TAB 3: STATISTIK -->
			<Tabs.Content value="stats" class="space-y-5">
				<div class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
					<StatCard
						label="Total Request"
						value={formatNumberId(profile.total_requests)}
						hint="Keseluruhan request akun"
						icon={Activity}
					/>
					<StatCard
						label="Total Traffic"
						value={profile.total_traffic_human}
						hint={`${formatNumberId(profile.total_traffic_bytes)} bytes`}
						icon={HardDrive}
					/>
					<StatCard
						label="API Key Aktif"
						value={formatNumberId(profile.api_keys_count)}
						hint="Kunci terdaftar di akun"
						icon={KeyRound}
					/>
					<StatCard
						label="Server Uptime"
						value={profile.server_uptime}
						hint="Waktu aktif backend Rust"
						icon={Zap}
						badge="Live"
					/>
				</div>

				<Card.Root>
					<Card.Header class="border-b border-[#ff2b5e]/16 pb-4">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<div>
								<Card.Title class="flex items-center gap-2 text-base">
									<BarChart3 class="size-4 text-[#ff2b5e]" />
									<span>Tren Request 7 Hari Terakhir</span>
								</Card.Title>
								<Card.Description>
									Data riil dari tabel log permintaan server tanpa angka simulasi.
								</Card.Description>
							</div>

							<div class="inline-flex rounded-lg border border-white/10 bg-[#12050a] p-0.5 text-xs">
								<button
									type="button"
									onclick={() => (chartMode = 'area')}
									class="cursor-pointer rounded-md px-3 py-1 font-medium transition-colors {chartMode === 'area'
										? 'bg-[#ff2b5e]/25 text-white'
										: 'text-[#9b808b] hover:text-white'}"
								>
									Garis
								</button>
								<button
									type="button"
									onclick={() => (chartMode = 'bar')}
									class="cursor-pointer rounded-md px-3 py-1 font-medium transition-colors {chartMode === 'bar'
										? 'bg-[#ff2b5e]/25 text-white'
										: 'text-[#9b808b] hover:text-white'}"
								>
									Batang
								</button>
							</div>
						</div>
					</Card.Header>
					<Card.Content class="space-y-5 pt-5">
						<ProfileSparkline points={dailyRequests} mode={chartMode} height={200} />

						{#if dailyRequests.length > 0}
							<div class="overflow-hidden rounded-xl border border-[#ff2b5e]/18 bg-[#0f0509]">
								<Table.Root>
									<Table.Header>
										<Table.Row>
											<Table.Head>Tanggal</Table.Head>
											<Table.Head>Hari</Table.Head>
											<Table.Head class="hidden sm:table-cell">Proporsi</Table.Head>
											<Table.Head class="text-right">Jumlah Request</Table.Head>
										</Table.Row>
									</Table.Header>
									<Table.Body>
										{#each dailyRequests as day (day.full_date)}
											{@const pct =
												maxDailyCount > 0
													? Math.round((day.count / maxDailyCount) * 100)
													: 0}
											<Table.Row>
												<Table.Cell class="font-mono text-xs text-white">
													{day.full_date}
												</Table.Cell>
												<Table.Cell class="text-xs text-[#dac6ce]">{day.label}</Table.Cell>
												<Table.Cell class="hidden sm:table-cell">
													<div class="h-2 w-full max-w-[200px] overflow-hidden rounded-full bg-white/8">
														<div
															class="h-full rounded-full bg-gradient-to-r from-[#c81242] to-[#ff2b5e]"
															style:width="{pct}%"
														></div>
													</div>
												</Table.Cell>
												<Table.Cell class="text-right font-mono text-xs font-bold text-[#fda4af]">
													{formatNumberId(day.count)} req
												</Table.Cell>
											</Table.Row>
										{/each}
									</Table.Body>
								</Table.Root>
							</div>
						{/if}
					</Card.Content>
				</Card.Root>
			</Tabs.Content>

			<!-- TAB 4: AKTIVITAS -->
			<Tabs.Content value="activity">
				<Card.Root>
					<Card.Header class="border-b border-[#ff2b5e]/16 pb-4">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<div>
								<Card.Title class="flex items-center gap-2 text-base">
									<Clock class="size-4 text-[#ff2b5e]" />
									<span>Riwayat Aktivitas API Anda</span>
								</Card.Title>
								<Card.Description>
									Log permintaan API terbaru yang tercatat untuk akun @{user.username}.
								</Card.Description>
							</div>
							<Button
								variant="outline"
								size="sm"
								onclick={() => loadProfile(true)}
								disabled={refreshing}
							>
								<RefreshCw class="size-3.5 {refreshing ? 'animate-spin' : ''}" />
								<span>Refresh</span>
							</Button>
						</div>
					</Card.Header>

					<Card.Content class="pt-5">
						{#if recentActivities.length === 0}
							<EmptyState
								icon={Activity}
								title="Belum Ada Riwayat Aktivitas"
								description="Belum ada permintaan API yang tercatat untuk akun Anda. Coba kirim permintaan di Playground untuk mulai melihat log."
							>
								{#snippet action()}
									<Button href="/playground" size="sm">
										<Terminal class="size-3.5" />
										<span>Buka API Playground</span>
									</Button>
								{/snippet}
							</EmptyState>
						{:else}
							<!-- Mobile Stacked Cards (< sm) -->
							<div class="space-y-2.5 sm:hidden">
								{#each recentActivities as log (log.id)}
									<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3.5 space-y-2">
										<div class="flex items-center justify-between gap-2">
											<MethodBadge method={log.method} size="sm" />
											<StatusBadge status={log.status_code} />
										</div>
										<code class="block break-all font-mono text-xs text-white">
											{log.endpoint}
										</code>
										<div class="flex flex-wrap items-center justify-between gap-2 text-[11px] text-[#9b808b]">
											<span class="font-mono">
												{log.duration_ms} ms · {formatBytes(log.bytes_sent)}
											</span>
											<span>{relativeTimeId(log.timestamp)}</span>
										</div>
									</div>
								{/each}
							</div>

							<!-- Tablet & Desktop Table (>= sm) -->
							<div class="hidden overflow-hidden rounded-xl border border-[#ff2b5e]/20 bg-[#0f0509] sm:block">
								<Table.Root>
									<Table.Header>
										<Table.Row>
											<Table.Head>Metode</Table.Head>
											<Table.Head>Endpoint</Table.Head>
											<Table.Head>Status</Table.Head>
											<Table.Head>Durasi</Table.Head>
											<Table.Head class="hidden md:table-cell">Ukuran</Table.Head>
											<Table.Head class="text-right">Waktu</Table.Head>
										</Table.Row>
									</Table.Header>
									<Table.Body>
										{#each recentActivities as log (log.id)}
											<Table.Row>
												<Table.Cell>
													<MethodBadge method={log.method} size="sm" />
												</Table.Cell>
												<Table.Cell class="max-w-[280px] font-mono text-xs text-white">
													<span class="block break-all">{log.endpoint}</span>
												</Table.Cell>
												<Table.Cell>
													<StatusBadge status={log.status_code} />
												</Table.Cell>
												<Table.Cell class="font-mono text-xs text-[#f3e4ea]">
													{log.duration_ms} ms
												</Table.Cell>
												<Table.Cell class="hidden font-mono text-xs text-[#9b808b] md:table-cell">
													{formatBytes(log.bytes_sent)}
												</Table.Cell>
												<Table.Cell class="text-right text-xs text-[#9b808b]">
													<span title={formatDateTimeId(log.timestamp)}>
														{relativeTimeId(log.timestamp)}
													</span>
												</Table.Cell>
											</Table.Row>
										{/each}
									</Table.Body>
								</Table.Root>
							</div>
						{/if}
					</Card.Content>
				</Card.Root>
			</Tabs.Content>
		</Tabs.Root>

		<!-- Edit Profile Dialog -->
		<ProfileEditDialog
			bind:open={editOpen}
			{user}
			onSaved={() => loadProfile(true)}
		/>

		<!-- Delete API Key Confirm Dialog -->
		<ConfirmDialog
			bind:open={deleteConfirmOpen}
			title="Hapus API Key?"
			description={deleteTarget
				? `API Key "${deleteTarget.name}" akan dihapus permanen dan tidak lagi dapat digunakan untuk autentikasi.`
				: 'API Key ini akan dihapus permanen.'}
			confirmLabel="Ya, Hapus Key"
			destructive
			loading={deletingKey}
			onConfirm={confirmDeleteKey}
		/>
	{/if}
</div>
