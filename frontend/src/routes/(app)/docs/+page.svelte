<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import {
		Activity,
		ArrowRight,
		BookOpen,
		Calendar,
		Check,
		Code2,
		Copy,
		Cpu,
		Eye,
		EyeOff,
		HardDrive,
		History,
		KeyRound,
		MemoryStick,
		RefreshCw,
		Rocket,
		Server,
		ShieldAlert,
		Terminal,
		User,
		X,
		Zap
	} from 'lucide-svelte';
	import PageHero from '$lib/components/PageHero.svelte';
	import StatCard from '$lib/components/StatCard.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import CodeBlock from '$lib/components/CodeBlock.svelte';
	import MarkdownView from '$lib/components/MarkdownView.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ChangelogCategoryBadge from '$lib/components/user/ChangelogCategoryBadge.svelte';
	import * as Alert from '$lib/components/ui/alert';
	import * as Card from '$lib/components/ui/card';
	import * as Tabs from '$lib/components/ui/tabs';
	import * as Avatar from '$lib/components/ui/avatar';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import { toast } from '$lib/components/ui/sonner';
	import { ApiError, docsApi, profileApi, resolveAssetUrl, statsApi } from '$lib/api';
	import { session } from '$lib/stores/session.svelte';
	import { formatDateId, formatDateTimeId, formatNumberId } from '$lib/utils/format';
	import type {
		ApiKeyRecord,
		DocsOverview,
		ProfileStatsResponse,
		StatsResponse
	} from '$lib/types/api';

	let loading = $state(true);
	let loadError = $state<string | null>(null);

	let overview = $state<DocsOverview | null>(null);
	let profile = $state<ProfileStatsResponse | null>(null);
	let stats = $state<StatsResponse | null>(null);

	let refreshingStats = $state(false);
	let statsUpdatedAt = $state<string | null>(null);
	let statsLatencyMs = $state<number | null>(null);

	let dismissAdminAlert = $state(false);
	let snippetTab = $state<'curl' | 'fetch'>('curl');
	let selectedDocSlug = $state<string>('');
	let copiedKeyId = $state<number | null>(null);
	let revealedKeyIds = $state<Record<number, boolean>>({});

	const showAdminOnlyAlert = $derived(
		!dismissAdminAlert && page.url.searchParams.get('error') === 'admin_only'
	);

	const originUrl = $derived(
		typeof window !== 'undefined' ? window.location.origin : 'http://127.0.0.1:19133'
	);

	const user = $derived(profile?.user ?? session.user);
	const userApiKeys = $derived<ApiKeyRecord[]>(profile?.api_keys ?? session.apiKeys ?? []);
	const firstActiveKey = $derived(
		userApiKeys.find((k) => k.status?.toLowerCase() === 'active') ?? userApiKeys[0] ?? null
	);

	const apiKeyTokenPreview = $derived(
		firstActiveKey ? firstActiveKey.key_value : '<YOUR_API_KEY>'
	);

	const curlExample = $derived(
		`curl -X GET "${originUrl}/api/stats" \\\n  -H "Authorization: Bearer ${apiKeyTokenPreview}" \\\n  -H "Accept: application/json"`
	);

	const fetchExample = $derived(
		`const response = await fetch('${originUrl}/api/stats', {\n  method: 'GET',\n  credentials: 'include',\n  headers: {\n    'Authorization': 'Bearer ${apiKeyTokenPreview}',\n    'Accept': 'application/json'\n  }\n});\n\nconst data = await response.json();\nconsole.log(data.device);`
	);

	const statsJsonPreview = $derived(stats ? JSON.stringify(stats, null, 2) : '');

	const latestChangelogs = $derived(
		(overview?.changelogs ?? []).filter((c) => c.status === 'published').slice(0, 3)
	);

	const docArticles = $derived(overview?.docs ?? []);
	const activeDocArticle = $derived(
		docArticles.find((d) => d.slug === selectedDocSlug) ?? docArticles[0] ?? null
	);

	const ramPercent = $derived.by(() => {
		const mem = stats?.device.memory;
		if (!mem || !mem.total_bytes) return 0;
		return Math.min(100, Math.max(0, Math.round((mem.used_bytes / mem.total_bytes) * 100)));
	});

	const diskPercent = $derived.by(() => {
		const disk = stats?.device.disk;
		if (!disk || !disk.total_bytes) return 0;
		const usedBytes = Math.max(0, disk.total_bytes - disk.free_bytes);
		return Math.min(100, Math.max(0, Math.round((usedBytes / disk.total_bytes) * 100)));
	});

	function maskKey(val: string): string {
		if (val.length <= 14) return val;
		return `${val.slice(0, 10)}••••••••${val.slice(-4)}`;
	}

	function toggleRevealKey(id: number) {
		revealedKeyIds = { ...revealedKeyIds, [id]: !revealedKeyIds[id] };
	}

	async function copyApiKey(key: ApiKeyRecord) {
		try {
			await navigator.clipboard.writeText(key.key_value);
			copiedKeyId = key.id;
			toast.success(`API Key "${key.name}" disalin ke clipboard.`);
			setTimeout(() => {
				if (copiedKeyId === key.id) copiedKeyId = null;
			}, 1800);
		} catch {
			toast.error('Gagal menyalin API Key.');
		}
	}

	async function loadDashboard() {
		loading = true;
		loadError = null;
		const t0 = performance.now();

		try {
			const [ovRes, profRes, stRes] = await Promise.allSettled([
				docsApi.getDocsOverview(),
				profileApi.getProfile(),
				statsApi.getStats()
			]);

			const errors: string[] = [];

			if (ovRes.status === 'fulfilled') {
				overview = ovRes.value;
				if (!selectedDocSlug && ovRes.value.docs.length > 0) {
					selectedDocSlug = ovRes.value.docs[0].slug;
				}
			} else {
				errors.push(
					ovRes.reason instanceof ApiError ? ovRes.reason.message : 'overview dokumentasi'
				);
			}

			if (profRes.status === 'fulfilled') {
				profile = profRes.value;
			} else {
				errors.push(
					profRes.reason instanceof ApiError ? profRes.reason.message : 'profil pengguna'
				);
			}

			if (stRes.status === 'fulfilled') {
				stats = stRes.value;
				statsLatencyMs = Math.round(performance.now() - t0);
				statsUpdatedAt = new Date().toISOString();
			} else {
				errors.push(
					stRes.reason instanceof ApiError ? stRes.reason.message : 'statistik server'
				);
			}

			if (errors.length === 3) {
				loadError =
					'Gagal memuat data dashboard dari server Rust. Periksa koneksi atau muat ulang halaman.';
			}
		} finally {
			loading = false;
		}
	}

	async function refreshLiveStats() {
		refreshingStats = true;
		const t0 = performance.now();
		try {
			const fresh = await statsApi.getStats();
			stats = fresh;
			statsLatencyMs = Math.round(performance.now() - t0);
			statsUpdatedAt = new Date().toISOString();
			toast.success(`Live stats diperbarui (${statsLatencyMs} ms).`);
		} catch (err) {
			const msg = err instanceof ApiError ? err.message : 'Gagal memuat ulang /api/stats.';
			toast.error(msg);
		} finally {
			refreshingStats = false;
		}
	}

	onMount(() => {
		loadDashboard();
	});
</script>

<svelte:head>
	<title>Dashboard Docs — High School DxD Web API</title>
</svelte:head>

<div class="space-y-6">
	<!-- Admin-only redirect alert -->
	{#if showAdminOnlyAlert}
		<Alert.Root variant="destructive" class="items-center justify-between">
			<div class="flex items-start gap-3">
				<ShieldAlert class="mt-0.5 size-4 shrink-0 text-rose-400" />
				<div>
					<Alert.Title>Akses Ditolak</Alert.Title>
					<Alert.Description>
						Akses ditolak: Halaman Admin hanya untuk Administrator.
					</Alert.Description>
				</div>
			</div>
			<button
				type="button"
				onclick={() => (dismissAdminAlert = true)}
				aria-label="Tutup peringatan"
				class="inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md text-rose-300 transition-colors hover:bg-rose-500/20 hover:text-white"
			>
				<X class="size-4" />
			</button>
		</Alert.Root>
	{/if}

	<!-- Page Hero -->
	<PageHero
		eyebrow="Portal Developer"
		title="Selamat Datang di High School DxD"
		accentTitle="Web API Docs"
		subtitle="Dokumentasi resmi Web API — pantau telemetri server Rust secara real-time, kelola API Key pribadi, dan uji langsung seluruh endpoint interaktif."
		image="/images/hero-rias.png"
		imageAlt="Rias Gremory — High School DxD Web API Docs"
	>
		{#snippet badge()}
			{#if overview?.version}
				<Badge variant="outline" class="font-mono text-[11px]">{overview.version}</Badge>
			{/if}
			{#if stats}
				<StatusBadge status={stats.status ? 'online' : 'offline'} dot />
			{/if}
		{/snippet}
		{#snippet actions()}
			<Button href="/playground">
				<Terminal class="size-4" />
				<span>Buka Playground</span>
				<ArrowRight class="size-4" />
			</Button>
			<Button href="/endpoints" variant="outline">
				<Code2 class="size-4" />
				<span>Lihat Endpoint</span>
			</Button>
		{/snippet}
	</PageHero>

	{#if loading}
		<LoadingState variant="cards" count={4} />
		<LoadingState variant="page" />
	{:else if loadError}
		<ErrorState
			title="Gagal Memuat Dashboard Developer"
			message={loadError}
			onRetry={loadDashboard}
		/>
	{:else}
		<!-- 4 Live KPI StatCards -->
		<section class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4" aria-label="Statistik Utama">
			<StatCard
				label="Total Endpoint"
				value={formatNumberId(overview?.endpoints_count ?? 0)}
				hint="Tersedia di katalog API"
				icon={Code2}
				href="/endpoints"
			/>
			<StatCard
				label="Request Anda"
				value={formatNumberId(profile?.total_requests ?? 0)}
				hint={profile ? `Total traffic ${profile.total_traffic_human}` : 'Trafik tercatat'}
				icon={Activity}
				href="/profile"
			/>
			<StatCard
				label="API Key Aktif"
				value={formatNumberId(profile?.api_keys_count ?? userApiKeys.length)}
				hint="Kunci autentikasi pribadi"
				icon={KeyRound}
				href="/profile"
			/>
			<StatCard
				label="Server Uptime"
				value={stats?.device.uptime || overview?.uptime_human || '—'}
				hint={stats ? `${stats.device.runner} · ${stats.service}` : 'Status server Rust'}
				icon={Zap}
				badge={stats?.status ? 'Online' : undefined}
			/>
		</section>

		<!-- Quick Start: Interactive Code Examples + Live /api/stats Response -->
		<section class="space-y-3" aria-label="Mulai dengan Cepat">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<div class="flex items-center gap-2.5">
					<div
						class="flex size-8 items-center justify-center rounded-lg border border-[#ff2b5e]/35 bg-[#ff2b5e]/15 text-[#ff2b5e]"
					>
						<Rocket class="size-4" />
					</div>
					<div>
						<h2 class="text-base font-bold text-white sm:text-lg">Mulai dengan Cepat</h2>
						<p class="text-xs text-[#9b808b]">
							Contoh panggilan langsung ke <code class="font-mono text-[#fda4af]">GET /api/stats</code> dan respons live dari server.
						</p>
					</div>
				</div>
				<Button href="/playground" variant="ghost" size="sm" class="text-[#fda4af]">
					<span>Uji Endpoint Lainnya</span>
					<ArrowRight class="size-3.5" />
				</Button>
			</div>

			<div class="grid grid-cols-1 gap-5 lg:grid-cols-2">
				<!-- Left: Interactive Code Examples -->
				<Card.Root class="min-w-0">
					<Card.Header class="pb-3">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<Card.Title class="text-sm sm:text-base">Contoh Request</Card.Title>
							{#if firstActiveKey}
								<Badge variant="success" class="max-w-full truncate">
									Menggunakan key: {firstActiveKey.name}
								</Badge>
							{:else}
								<Badge variant="secondary">Placeholder API Key</Badge>
							{/if}
						</div>
						<Card.Description>
							{#if firstActiveKey}
								Header <code class="font-mono text-[#fda4af]">Authorization</code> otomatis memakai API Key aktif pertama Anda.
							{:else}
								Buat API Key di <a href="/profile" class="text-[#ff2b5e] underline">halaman Profil</a> untuk pelacakan request pribadi.
							{/if}
						</Card.Description>
					</Card.Header>
					<Card.Content class="space-y-3">
						<Tabs.Root bind:value={snippetTab}>
							<Tabs.List>
								<Tabs.Trigger value="curl">cURL</Tabs.Trigger>
								<Tabs.Trigger value="fetch">JavaScript Fetch</Tabs.Trigger>
							</Tabs.List>
							<Tabs.Content value="curl" class="pt-2">
								<CodeBlock code={curlExample} language="bash" title="cURL" maxHeight="300px" />
							</Tabs.Content>
							<Tabs.Content value="fetch" class="pt-2">
								<CodeBlock
									code={fetchExample}
									language="javascript"
									title="JavaScript (Fetch API)"
									maxHeight="300px"
								/>
							</Tabs.Content>
						</Tabs.Root>
					</Card.Content>
				</Card.Root>

				<!-- Right: Live /api/stats Response Preview -->
				<Card.Root class="min-w-0">
					<Card.Header class="pb-3">
						<div class="flex flex-wrap items-center justify-between gap-2">
							<div class="min-w-0">
								<Card.Title class="flex items-center gap-2 text-sm sm:text-base">
									<span>Live Response</span>
									<code class="rounded bg-[#ff2b5e]/15 px-1.5 py-0.5 font-mono text-xs text-[#fda4af]">
										/api/stats
									</code>
								</Card.Title>
								<Card.Description>
									{#if statsUpdatedAt}
										Diperbarui {formatDateTimeId(statsUpdatedAt)}
										{#if statsLatencyMs !== null}
											· <span class="font-mono text-emerald-400">{statsLatencyMs} ms</span>
										{/if}
									{:else}
										Respons JSON langsung dari backend Rust Axum.
									{/if}
								</Card.Description>
							</div>
							<Button
								variant="outline"
								size="sm"
								onclick={refreshLiveStats}
								disabled={refreshingStats}
							>
								<RefreshCw class="size-3.5 {refreshingStats ? 'animate-spin' : ''}" />
								<span>Muat Ulang Live Stats</span>
							</Button>
						</div>
					</Card.Header>
					<Card.Content>
						{#if stats}
							<CodeBlock
								code={statsJsonPreview}
								language="json"
								title="HTTP 200 OK — GET /api/stats"
								prettyJson
								maxHeight="300px"
							/>
						{:else}
							<ErrorState
								title="Live Stats Tidak Tersedia"
								message="Gagal mengambil respons dari GET /api/stats."
								onRetry={refreshLiveStats}
							/>
						{/if}
					</Card.Content>
				</Card.Root>
			</div>
		</section>

		<!-- Account & API Key Overview + Live Server Spec -->
		<section class="grid grid-cols-1 gap-5 lg:grid-cols-2" aria-label="Akun dan Spesifikasi Server">
			<!-- Account & API Keys Card -->
			<Card.Root class="flex min-w-0 flex-col">
				<Card.Header class="border-b border-[#ff2b5e]/14 pb-4">
					<div class="flex flex-wrap items-center justify-between gap-2">
						<Card.Title class="flex items-center gap-2 text-base">
							<User class="size-4 text-[#ff2b5e]" />
							<span>Akun &amp; API Key Anda</span>
						</Card.Title>
						<Button href="/profile" variant="outline" size="sm">
							<KeyRound class="size-3.5" />
							<span>Kelola Key</span>
						</Button>
					</div>
				</Card.Header>

				<Card.Content class="flex-1 space-y-4 pt-5">
					{#if user}
						<div
							class="flex flex-wrap items-center gap-3.5 rounded-xl border border-[#ff2b5e]/20 bg-[#100409]/90 p-3.5"
						>
							<Avatar.Root class="size-12 shrink-0 border-2 border-[#ff2b5e]">
								<Avatar.Image
									src={resolveAssetUrl(user.avatar_url, '/images/avatar-user.png')}
									alt={user.display_name || user.username}
								/>
								<Avatar.Fallback>
									{(user.display_name || user.username).slice(0, 2).toUpperCase()}
								</Avatar.Fallback>
							</Avatar.Root>
							<div class="min-w-0 flex-1">
								<div class="flex flex-wrap items-center gap-2">
									<p class="truncate text-sm font-bold text-white">
										{user.display_name || user.username}
									</p>
									<StatusBadge status={user.role} />
								</div>
								<p class="truncate text-xs text-[#9b808b]">
									@{user.username} · {user.email}
								</p>
							</div>
						</div>
					{/if}

					<div class="space-y-2.5">
						<div class="flex items-center justify-between text-xs">
							<span class="font-semibold text-[#dac6ce]">Daftar API Key Aktif</span>
							<span class="text-[#9b808b]">{userApiKeys.length} kunci</span>
						</div>

						{#if userApiKeys.length === 0}
							<div
								class="rounded-xl border border-dashed border-[#ff2b5e]/24 bg-[#0d0408]/60 p-4 text-center"
							>
								<p class="text-xs text-[#9b808b]">
									Anda belum membuat API Key pribadi. Buat API Key untuk autentikasi Bearer di script atau aplikasi Anda.
								</p>
								<Button href="/profile" size="sm" class="mt-3">
									<KeyRound class="size-3.5" />
									<span>Buat API Key di Profil</span>
								</Button>
							</div>
						{:else}
							<div class="space-y-2">
								{#each userApiKeys.slice(0, 4) as key (key.id)}
									{@const revealed = Boolean(revealedKeyIds[key.id])}
									<div
										class="flex flex-col gap-2 rounded-xl border border-white/10 bg-[#12050a]/90 p-3 sm:flex-row sm:items-center sm:justify-between"
									>
										<div class="min-w-0 flex-1">
											<div class="flex items-center gap-2">
												<span class="truncate text-xs font-bold text-white">{key.name}</span>
												<span class="text-[11px] text-[#9b808b]">
													{formatNumberId(key.requests_count)} hits
												</span>
											</div>
											<code class="mt-0.5 block break-all font-mono text-[11px] text-[#fda4af]">
												{revealed ? key.key_value : maskKey(key.key_value)}
											</code>
										</div>
										<div class="flex shrink-0 items-center gap-1.5">
											<Button
												variant="ghost"
												size="icon"
												class="size-8"
												onclick={() => toggleRevealKey(key.id)}
												aria-label={revealed ? 'Sembunyikan key' : 'Tampilkan key'}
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
												onclick={() => copyApiKey(key)}
											>
												{#if copiedKeyId === key.id}
													<Check class="size-3.5 text-emerald-400" />
													<span>Tersalin</span>
												{:else}
													<Copy class="size-3.5" />
													<span>Salin</span>
												{/if}
											</Button>
										</div>
									</div>
								{/each}
								{#if userApiKeys.length > 4}
									<p class="text-right text-xs text-[#9b808b]">
										+{userApiKeys.length - 4} kunci lainnya di
										<a href="/profile" class="text-[#ff2b5e] hover:underline">halaman Profil</a>.
									</p>
								{/if}
							</div>
						{/if}
					</div>
				</Card.Content>
			</Card.Root>

			<!-- Live Server Spec Card -->
			<Card.Root class="flex min-w-0 flex-col">
				<Card.Header class="border-b border-[#ff2b5e]/14 pb-4">
					<div class="flex flex-wrap items-center justify-between gap-2">
						<Card.Title class="flex items-center gap-2 text-base">
							<Server class="size-4 text-[#ff2b5e]" />
							<span>Spesifikasi Server Live</span>
						</Card.Title>
						{#if stats}
							<StatusBadge status={stats.status ? 'online' : 'offline'} dot />
						{/if}
					</div>
				</Card.Header>

				<Card.Content class="flex-1 pt-5">
					{#if stats}
						{@const d = stats.device}
						<div class="space-y-4">
							<!-- CPU & Rust Info -->
							<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
								<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3">
									<div class="flex items-center gap-2 text-[11px] font-semibold text-[#9b808b]">
										<Cpu class="size-3.5 text-[#ff2b5e]" />
										<span>Prosesor (CPU)</span>
									</div>
									<p class="mt-1 truncate text-xs font-bold text-white" title={d.cpu.model}>
										{d.cpu.model}
									</p>
									<p class="mt-0.5 text-[11px] text-[#b99fa9]">
										{d.cpu.cores} Core · Load: <span class="font-mono">{d.cpu.load_avg_readable}</span>
									</p>
								</div>

								<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3">
									<div class="flex items-center gap-2 text-[11px] font-semibold text-[#9b808b]">
										<Terminal class="size-3.5 text-[#ff2b5e]" />
										<span>Runtime &amp; Platform</span>
									</div>
									<p class="mt-1 truncate font-mono text-xs font-bold text-white">
										{d.rust}
									</p>
									<p class="mt-0.5 truncate text-[11px] text-[#b99fa9]">
										{d.platform} ({d.arch}) · {d.hostname}
									</p>
								</div>
							</div>

							<!-- RAM Usage Bar -->
							<div class="space-y-1.5 rounded-xl border border-white/10 bg-[#11050a]/90 p-3">
								<div class="flex items-center justify-between gap-2 text-xs">
									<span class="flex items-center gap-1.5 font-medium text-[#dac6ce]">
										<MemoryStick class="size-3.5 text-[#ff2b5e]" />
										Memori (RAM)
									</span>
									<span class="font-mono text-[11px] text-white">
										{d.memory.used} / {d.memory.total}
										<span class="text-[#fda4af]">({ramPercent}%)</span>
									</span>
								</div>
								<div class="h-2 w-full overflow-hidden rounded-full bg-white/8">
									<div
										class="h-full rounded-full bg-gradient-to-r from-[#ff2b5e] to-[#fb7185] transition-all"
										style:width="{ramPercent}%"
									></div>
								</div>
								<p class="text-[11px] text-[#9b808b]">
									Tersedia: {d.memory.available} · Proses RSS: {d.process.rss} (PID {d.process.pid})
								</p>
							</div>

							<!-- Disk Usage Bar -->
							<div class="space-y-1.5 rounded-xl border border-white/10 bg-[#11050a]/90 p-3">
								<div class="flex items-center justify-between gap-2 text-xs">
									<span class="flex items-center gap-1.5 font-medium text-[#dac6ce]">
										<HardDrive class="size-3.5 text-[#ff2b5e]" />
										Penyimpanan (Disk)
									</span>
									<span class="font-mono text-[11px] text-white">
										{d.disk.used} / {d.disk.total}
										<span class="text-[#fda4af]">({diskPercent}%)</span>
									</span>
								</div>
								<div class="h-2 w-full overflow-hidden rounded-full bg-white/8">
									<div
										class="h-full rounded-full bg-gradient-to-r from-[#c81242] to-[#ff2b5e] transition-all"
										style:width="{diskPercent}%"
									></div>
								</div>
								<p class="text-[11px] text-[#9b808b]">
									Ruang kosong: {d.disk.free} · Uptime proses: {d.process.uptime}
								</p>
							</div>
						</div>
					{:else}
						<EmptyState
							icon={Server}
							title="Spesifikasi Server Belum Dimuat"
							description="Data telemetri server tidak tersedia saat ini."
						/>
					{/if}
				</Card.Content>
			</Card.Root>
		</section>

		<!-- Docs Articles Section -->
		<section class="space-y-3" aria-label="Panduan Dokumentasi">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<div class="flex items-center gap-2.5">
					<div
						class="flex size-8 items-center justify-center rounded-lg border border-[#ff2b5e]/35 bg-[#ff2b5e]/15 text-[#ff2b5e]"
					>
						<BookOpen class="size-4" />
					</div>
					<div>
						<h2 class="text-base font-bold text-white sm:text-lg">Panduan Dokumentasi</h2>
						<p class="text-xs text-[#9b808b]">
							Artikel resmi dari database dokumentasi platform.
						</p>
					</div>
				</div>
				<Badge variant="secondary">{docArticles.length} artikel</Badge>
			</div>

			{#if docArticles.length === 0}
				<EmptyState
					icon={BookOpen}
					title="Belum Ada Artikel Dokumentasi"
					description="Artikel panduan akan muncul di sini setelah ditambahkan melalui panel dokumentasi."
				/>
			{:else}
				<div class="grid grid-cols-1 gap-4 lg:grid-cols-12">
					<!-- Article List Selector -->
					<div class="space-y-2 lg:col-span-4">
						{#each docArticles as doc (doc.id)}
							{@const isActive = activeDocArticle?.slug === doc.slug}
							<button
								type="button"
								onclick={() => (selectedDocSlug = doc.slug)}
								class="w-full cursor-pointer rounded-xl border p-3.5 text-left transition-all {isActive
									? 'dxd-nav-pill-active'
									: 'dxd-card hover:border-[#ff2b5e]/45'}"
							>
								<div class="flex items-center justify-between gap-2">
									<span class="truncate text-sm font-bold text-white">{doc.title}</span>
									<Badge variant="outline" class="shrink-0 font-mono text-[10px]">
										{doc.version}
									</Badge>
								</div>
								<div class="mt-1 flex items-center justify-between gap-2 text-[11px] text-[#b99fa9]">
									<span class="truncate">{doc.category}</span>
									<span class="shrink-0">{formatDateId(doc.updated_at)}</span>
								</div>
							</button>
						{/each}
					</div>

					<!-- Selected Article Markdown Content -->
					<Card.Root class="min-w-0 lg:col-span-8">
						{#if activeDocArticle}
							<Card.Header class="border-b border-[#ff2b5e]/16 pb-4">
								<div class="flex flex-wrap items-center gap-2">
									<Badge>{activeDocArticle.category}</Badge>
									<Badge variant="outline" class="font-mono">{activeDocArticle.version}</Badge>
									<span class="text-xs text-[#9b808b]">
										Diperbarui {formatDateId(activeDocArticle.updated_at)}
									</span>
								</div>
								<Card.Title class="pt-1 text-lg">{activeDocArticle.title}</Card.Title>
							</Card.Header>
							<Card.Content class="pt-5">
								<MarkdownView content={activeDocArticle.content} />
							</Card.Content>
						{/if}
					</Card.Root>
				</div>
			{/if}
		</section>

		<!-- Latest Published Changelogs + Quick Links -->
		<section class="grid grid-cols-1 gap-5 lg:grid-cols-12" aria-label="Changelog Terbaru dan Tautan Cepat">
			<!-- Latest Changelogs -->
			<div class="space-y-3 lg:col-span-8">
				<div class="flex items-center justify-between gap-2">
					<div class="flex items-center gap-2">
						<History class="size-4 text-[#ff2b5e]" />
						<h2 class="text-base font-bold text-white">Changelog Terbaru</h2>
					</div>
					<Button href="/changelogs" variant="ghost" size="sm" class="text-[#fda4af]">
						<span>Semua Changelog</span>
						<ArrowRight class="size-3.5" />
					</Button>
				</div>

				{#if latestChangelogs.length === 0}
					<EmptyState
						icon={History}
						title="Belum Ada Changelog Terpublikasi"
						description="Catatan rilis terbaru akan ditampilkan di sini begitu dipublikasikan."
					/>
				{:else}
					<div class="space-y-3">
						{#each latestChangelogs as cl (cl.id)}
							<a
								href={`/changelogs/${cl.id}`}
								class="dxd-card dxd-card-interactive block rounded-xl p-4 no-underline"
							>
								<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
									<div class="min-w-0 flex-1 space-y-1.5">
										<div class="flex flex-wrap items-center gap-2">
											<Badge class="font-mono">{cl.version}</Badge>
											<ChangelogCategoryBadge category={cl.category} />
											<span class="inline-flex items-center gap-1 text-[11px] text-[#9b808b]">
												<Calendar class="size-3" />
												{formatDateId(cl.release_date)}
											</span>
										</div>
										<h3 class="truncate text-sm font-bold text-white sm:text-base">
											{cl.title}
										</h3>
										{#if cl.summary}
											<p class="line-clamp-2 text-xs leading-relaxed text-[#b99fa9]">
												{cl.summary}
											</p>
										{/if}
									</div>
									<span
										class="inline-flex shrink-0 items-center gap-1 text-xs font-semibold text-[#ff2b5e]"
									>
										<span>Detail</span>
										<ArrowRight class="size-3.5" />
									</span>
								</div>
							</a>
						{/each}
					</div>
				{/if}
			</div>

			<!-- Quick Links -->
			<div class="space-y-3 lg:col-span-4">
				<h2 class="text-base font-bold text-white">Tautan Cepat</h2>
				<div class="grid grid-cols-1 gap-3">
					<a
						href="/endpoints"
						class="dxd-card dxd-card-interactive flex items-center gap-3.5 rounded-xl p-4 no-underline"
					>
						<div
							class="flex size-10 shrink-0 items-center justify-center rounded-xl border border-[#ff2b5e]/35 bg-[#ff2b5e]/12 text-[#ff2b5e]"
						>
							<Code2 class="size-5" />
						</div>
						<div class="min-w-0 flex-1">
							<p class="text-sm font-bold text-white">Katalog Endpoint</p>
							<p class="truncate text-xs text-[#9b808b]">
								Referensi lengkap parameter &amp; respons API
							</p>
						</div>
						<ArrowRight class="size-4 shrink-0 text-[#9b808b]" />
					</a>

					<a
						href="/playground"
						class="dxd-card dxd-card-interactive flex items-center gap-3.5 rounded-xl p-4 no-underline"
					>
						<div
							class="flex size-10 shrink-0 items-center justify-center rounded-xl border border-[#ff2b5e]/35 bg-[#ff2b5e]/12 text-[#ff2b5e]"
						>
							<Terminal class="size-5" />
						</div>
						<div class="min-w-0 flex-1">
							<p class="text-sm font-bold text-white">Live API Playground</p>
							<p class="truncate text-xs text-[#9b808b]">
								Kirim HTTP request nyata &amp; cek latensi
							</p>
						</div>
						<ArrowRight class="size-4 shrink-0 text-[#9b808b]" />
					</a>

					<a
						href="/profile"
						class="dxd-card dxd-card-interactive flex items-center gap-3.5 rounded-xl p-4 no-underline"
					>
						<div
							class="flex size-10 shrink-0 items-center justify-center rounded-xl border border-[#ff2b5e]/35 bg-[#ff2b5e]/12 text-[#ff2b5e]"
						>
							<KeyRound class="size-5" />
						</div>
						<div class="min-w-0 flex-1">
							<p class="text-sm font-bold text-white">Profil &amp; API Key</p>
							<p class="truncate text-xs text-[#9b808b]">
								Kelola kunci API, statistik &amp; aktivitas
							</p>
						</div>
						<ArrowRight class="size-4 shrink-0 text-[#9b808b]" />
					</a>
				</div>
			</div>
		</section>
	{/if}
</div>
