<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Activity,
		ArrowRight,
		BookOpen,
		Calendar,
		CheckCircle2,
		Code2,
		Cpu,
		History,
		KeyRound,
		Layers,
		LayoutDashboard,
		LogIn,
		Server,
		Shield,
		Terminal,
		Zap
	} from 'lucide-svelte';
	import PublicLayout from '$lib/layouts/PublicLayout.svelte';
	import StatCard from '$lib/components/StatCard.svelte';
	import MethodBadge from '$lib/components/MethodBadge.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import { Skeleton } from '$lib/components/ui/skeleton';
	import { changelogsApi, docsApi, statsApi, resolveAssetUrl } from '$lib/api';
	import { session } from '$lib/stores/session.svelte';
	import { formatDateId, formatNumberId } from '$lib/utils/format';
	import type { ChangelogRecord, EndpointRecord, StatsResponse } from '$lib/types/api';

	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let endpoints = $state<EndpointRecord[]>([]);
	let stats = $state<StatsResponse | null>(null);
	let changelogs = $state<ChangelogRecord[]>([]);

	async function loadHomeData() {
		loading = true;
		loadError = null;
		try {
			const [epRes, statsRes, clRes] = await Promise.allSettled([
				docsApi.listEndpoints(),
				statsApi.getStats(),
				changelogsApi.listChangelogs()
			]);

			const failures: string[] = [];

			if (epRes.status === 'fulfilled') {
				endpoints = epRes.value;
			} else {
				failures.push('katalog endpoint');
			}

			if (statsRes.status === 'fulfilled') {
				stats = statsRes.value;
			} else {
				failures.push('statistik server');
			}

			if (clRes.status === 'fulfilled') {
				changelogs = clRes.value.filter((c) => c.status === 'published');
			} else {
				failures.push('changelog');
			}

			if (failures.length === 3) {
				loadError =
					'Tidak dapat terhubung ke server Rust API. Pastikan layanan backend sedang berjalan.';
			}
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		loadHomeData();
	});

	interface CategoryGroup {
		name: string;
		count: number;
		sample: EndpointRecord;
	}

	const categoryGroups = $derived.by<CategoryGroup[]>(() => {
		const map = new Map<string, EndpointRecord[]>();
		for (const ep of endpoints) {
			const key = ep.category?.trim() || 'Umum';
			const list = map.get(key) ?? [];
			list.push(ep);
			map.set(key, list);
		}
		return Array.from(map.entries()).map(([name, list]) => ({
			name,
			count: list.length,
			sample: list[0]
		}));
	});

	const latestChangelogs = $derived(changelogs.slice(0, 3));
</script>

<svelte:head>
	<title>High School DxD — Web API Platform</title>
</svelte:head>

<PublicLayout>
	<!-- ── HERO SECTION ── -->
	<section class="relative overflow-hidden border-b border-[#ff2b5e]/16">
		<!-- Full-bleed Rias Hero Artwork -->
		<div class="pointer-events-none absolute inset-0 z-0">
			<img
				src="/images/home-hero.png"
				alt="Rias Gremory — High School DxD Web API"
				class="h-full w-full object-cover object-right opacity-45 md:opacity-85"
			/>
			<div
				class="absolute inset-0 bg-gradient-to-r from-[#0b0306] via-[#0b0306]/90 to-[#0b0306]/30 md:via-[#0b0306]/82 md:to-transparent"
			></div>
			<div
				class="absolute inset-0 bg-gradient-to-t from-[#0b0306] via-transparent to-[#0b0306]/30"
			></div>
		</div>

		<!-- Subtle decorative crimson petals -->
		<div class="dxd-petal top-10 left-[38%] hidden rotate-[25deg] md:block" aria-hidden="true"></div>
		<div
			class="dxd-petal top-44 left-[44%] hidden h-[9px] w-[15px] -rotate-[30deg] md:block"
			aria-hidden="true"
		></div>
		<div class="dxd-petal top-28 left-[5%] hidden rotate-[14deg] lg:block" aria-hidden="true"></div>

		<div
			class="relative z-10 mx-auto flex min-h-[420px] max-w-7xl flex-col justify-center px-4 py-12 sm:px-6 sm:py-16 lg:min-h-[470px] lg:px-8"
		>
			<div class="max-w-xl">
				<div class="mb-4 flex flex-wrap items-center gap-2">
					<span
						class="inline-flex items-center rounded-full border border-[#ff2b5e]/40 bg-[#871030]/35 px-3.5 py-1 text-xs font-semibold text-[#f6ced8]"
					>
						High School DxD Web API
					</span>
					{#if stats}
						<StatusBadge status={stats.status ? 'online' : 'offline'} dot />
					{:else if loading}
						<Skeleton class="h-6 w-20 rounded-full" />
					{/if}
				</div>

				<h1
					class="text-4xl font-extrabold italic leading-[1.06] tracking-tight text-white drop-shadow-[0_4px_24px_rgba(0,0,0,0.75)] sm:text-5xl lg:text-[54px]"
				>
					High School <span class="text-[#ff2b5e] dxd-crimson-glow">DxD</span><br />
					Web API
				</h1>

				<p class="mt-4 max-w-lg text-sm leading-relaxed text-[#e2ced6] sm:text-base">
					Platform Web API modern, cepat, dan terstruktur berbasis Rust, Axum &amp; SQLx untuk
					memantau telemetri server real-time, autentikasi developer, manajemen API Key, serta
					eksplorasi endpoint interaktif.
				</p>

				<!-- Hero CTAs -->
				<div class="mt-6 flex flex-wrap items-center gap-3">
					{#if session.isAuthenticated}
						<Button href="/docs" size="lg">
							<LayoutDashboard class="size-4" />
							<span>Buka Dashboard</span>
							<ArrowRight class="size-4" />
						</Button>
						<Button href="/endpoints" variant="outline" size="lg">
							<Code2 class="size-4" />
							<span>Jelajahi Endpoint</span>
						</Button>
						{#if session.isAdmin}
							<Button href="/admin" variant="secondary" size="lg">
								<Shield class="size-4 text-[#ff2b5e]" />
								<span>Admin Panel</span>
							</Button>
						{/if}
					{:else}
						<Button href="/register" size="lg">
							<span>Daftar Gratis</span>
							<ArrowRight class="size-4" />
						</Button>
						<Button href="/login" variant="outline" size="lg">
							<LogIn class="size-4" />
							<span>Masuk</span>
						</Button>
						<Button href="/endpoints" variant="secondary" size="lg">
							<BookOpen class="size-4 text-[#ff2b5e]" />
							<span>Jelajahi Endpoint</span>
						</Button>
					{/if}
				</div>

				<div class="mt-5 flex flex-wrap items-center gap-x-5 gap-y-2 text-xs text-[#b79ea9]">
					<span class="inline-flex items-center gap-1.5">
						<CheckCircle2 class="size-3.5 text-[#ff2b5e]" />
						Gratis untuk mulai
					</span>
					<span class="inline-flex items-center gap-1.5">
						<CheckCircle2 class="size-3.5 text-[#ff2b5e]" />
						Dokumentasi endpoint langsung
					</span>
					<span class="inline-flex items-center gap-1.5">
						<CheckCircle2 class="size-3.5 text-[#ff2b5e]" />
						Statistik server real-time
					</span>
				</div>
			</div>
		</div>
	</section>

	<!-- ── LIVE PLATFORM METRICS BAND (4 KPI CARDS — 100% REAL API DATA) ── -->
	<section class="relative z-20 mx-auto -mt-6 w-full max-w-7xl px-4 sm:px-6 lg:px-8">
		{#if loadError}
			<ErrorState
				title="Server API Belum Merespons"
				message={loadError}
				onRetry={loadHomeData}
			/>
		{:else if loading}
			<LoadingState variant="cards" count={4} />
		{:else}
			<div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
				<StatCard
					label="Total Endpoint Terdaftar"
					value={formatNumberId(endpoints.length)}
					hint={categoryGroups.length > 0 ? `${categoryGroups.length} kategori aktif` : 'Katalog API publik'}
					icon={Code2}
					href="/endpoints"
				/>
				<StatCard
					label="Status Server API"
					value={stats ? (stats.status ? 'Online' : 'Offline') : '—'}
					hint={stats ? `${stats.device.platform} • ${stats.device.arch}` : 'Data status tidak tersedia'}
					icon={Server}
					badge={stats?.status ? 'Aktif' : undefined}
				/>
				<StatCard
					label="Uptime Server"
					value={stats?.device.uptime || '—'}
					hint={stats ? `Proses: ${stats.device.process.uptime}` : 'Menunggu telemetri'}
					icon={Zap}
				/>
				<StatCard
					label="Runtime Backend"
					value={stats?.device.rust || '—'}
					hint={stats ? `${stats.device.cpu.cores} Core • RAM ${stats.device.memory.total}` : 'Rust Engine'}
					icon={Cpu}
				/>
			</div>
		{/if}
	</section>

	<!-- ── ENDPOINT CATEGORIES PREVIEW (Flanked by HD Akeno & Asia on XL screens) ── -->
	<section class="relative overflow-hidden py-14 sm:py-16">
		<img
			src="/images/akeno-sidebar.png"
			alt="Akeno Himejima"
			class="pointer-events-none absolute bottom-0 left-0 z-0 hidden w-48 opacity-65 drop-shadow-[0_12px_30px_rgba(0,0,0,0.65)] select-none xl:block 2xl:w-60"
		/>
		<img
			src="/images/asia-corner.png"
			alt="Asia Argento"
			class="pointer-events-none absolute right-0 bottom-0 z-0 hidden w-48 opacity-65 drop-shadow-[0_12px_30px_rgba(0,0,0,0.65)] select-none xl:block 2xl:w-56"
		/>

		<div class="relative z-10 mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
			<div class="mb-8 text-center">
				<div class="inline-flex items-center gap-3">
					<span class="h-0.5 w-8 bg-gradient-to-r from-transparent to-[#ff2b5e]"></span>
					<h2 class="text-2xl font-extrabold tracking-tight text-white sm:text-3xl">
						Kategori <span class="text-[#ff2b5e]">Endpoint</span>
					</h2>
					<span class="h-0.5 w-8 bg-gradient-to-l from-transparent to-[#ff2b5e]"></span>
				</div>
				<p class="mt-2 text-sm text-[#9b808b]">
					Ringkasan kategori endpoint langsung dari database katalog API aktif.
				</p>
			</div>

			{#if loading}
				<LoadingState variant="cards" count={4} />
			{:else if categoryGroups.length === 0}
				<EmptyState
					icon={Layers}
					title="Belum Ada Endpoint Terdaftar"
					description="Katalog endpoint saat ini masih kosong. Administrator dapat menambahkan endpoint melalui Admin Panel."
				/>
			{:else}
				<div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3">
					{#each categoryGroups as group (group.name)}
						<a
							href={`/endpoints?category=${encodeURIComponent(group.name)}`}
							class="dxd-card dxd-card-interactive group flex flex-col justify-between rounded-xl p-5"
						>
							<div>
								<div class="mb-3 flex items-center justify-between gap-2">
									<div
										class="flex size-10 items-center justify-center rounded-xl border border-[#ff2b5e]/28 bg-[#ff2b5e]/12 text-[#ff2b5e]"
									>
										<Layers class="size-5" />
									</div>
									<Badge variant="default">{group.count} Endpoint</Badge>
								</div>

								<h3 class="text-base font-bold text-white group-hover:text-[#fda4af]">
									{group.name}
								</h3>
								<p class="mt-1 line-clamp-2 text-xs leading-relaxed text-[#9b808b]">
									{group.sample.summary || group.sample.description || 'Lihat daftar endpoint dalam kategori ini.'}
								</p>
							</div>

							<div
								class="mt-4 flex items-center gap-2 rounded-lg border border-white/8 bg-[#0e0408]/90 px-2.5 py-2"
							>
								<MethodBadge method={group.sample.method} />
								<code class="truncate font-mono text-[11.5px] text-[#e5d4db]">
									{group.sample.path}
								</code>
							</div>
						</a>
					{/each}
				</div>

				<div class="mt-7 text-center">
					<Button href="/endpoints" variant="outline">
						<span>Lihat Semua {endpoints.length} Endpoint</span>
						<ArrowRight class="size-4" />
					</Button>
				</div>
			{/if}
		</div>
	</section>

	<!-- ── LATEST PUBLISHED CHANGELOGS ── -->
	<section class="border-t border-[#ff2b5e]/16 bg-[#0e0408]/65 py-14 sm:py-16">
		<div class="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
			<div class="mb-8 flex flex-col items-start justify-between gap-3 sm:flex-row sm:items-end">
				<div>
					<p class="text-xs font-bold tracking-widest text-[#ff2b5e] uppercase">
						Catatan Rilis Resmi
					</p>
					<h2 class="mt-1 text-2xl font-extrabold tracking-tight text-white sm:text-3xl">
						Changelog <span class="text-[#ff2b5e]">Terbaru</span>
					</h2>
				</div>
				<Button href="/changelogs" variant="outline" size="sm">
					<History class="size-3.5" />
					<span>Semua Changelog</span>
					<ArrowRight class="size-3.5" />
				</Button>
			</div>

			{#if loading}
				<div class="grid grid-cols-1 gap-5 md:grid-cols-3">
					{#each Array(3) as _, i (i)}
						<Skeleton class="h-64 w-full rounded-2xl" />
					{/each}
				</div>
			{:else if latestChangelogs.length === 0}
				<EmptyState
					icon={History}
					title="Belum Ada Changelog Dipublikasikan"
					description="Catatan rilis terbaru akan tampil otomatis di sini segera setelah dipublikasikan."
				/>
			{:else}
				<div class="grid grid-cols-1 gap-5 md:grid-cols-3">
					{#each latestChangelogs as cl (cl.id)}
						<a
							href={`/changelogs/${cl.id}`}
							class="dxd-card dxd-card-interactive group flex flex-col overflow-hidden rounded-2xl"
						>
							<div class="relative h-36 w-full overflow-hidden bg-[#1a0810]">
								<img
									src={resolveAssetUrl(cl.cover_image, '/images/cover-rias.png')}
									alt={cl.title}
									class="h-full w-full object-cover object-top transition-transform duration-300 group-hover:scale-105"
								/>
								<div
									class="absolute inset-0 bg-gradient-to-t from-[#14060c] via-[#14060c]/30 to-transparent"
								></div>
								<div class="absolute top-3 left-3 flex flex-wrap items-center gap-1.5">
									<Badge variant="default" class="font-mono">{cl.version}</Badge>
									<Badge variant="secondary">{cl.category}</Badge>
								</div>
							</div>

							<div class="flex flex-1 flex-col p-5">
								<div class="mb-2 flex items-center gap-1.5 text-[11.5px] text-[#9b808b]">
									<Calendar class="size-3.5 text-[#ff2b5e]" />
									<span>{formatDateId(cl.release_date)}</span>
								</div>
								<h3 class="line-clamp-2 text-base font-bold text-white group-hover:text-[#fda4af]">
									{cl.title}
								</h3>
								<p class="mt-2 line-clamp-3 flex-1 text-xs leading-relaxed text-[#b99fa9]">
									{cl.summary || 'Lihat detail lengkap perubahan dan peningkatan pada rilis ini.'}
								</p>
								<span
									class="mt-4 inline-flex items-center gap-1 text-xs font-semibold text-[#ff2b5e]"
								>
									Baca Selengkapnya
									<ArrowRight class="size-3.5 transition-transform group-hover:translate-x-0.5" />
								</span>
							</div>
						</a>
					{/each}
				</div>
			{/if}
		</div>
	</section>

	<!-- ── PLATFORM CAPABILITIES STRIP ── -->
	<section class="border-t border-[#ff2b5e]/16 py-12 sm:py-14">
		<div class="mx-auto max-w-6xl px-4 sm:px-6 lg:px-8">
			<div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
				<a
					href="/endpoints"
					class="dxd-card dxd-card-interactive flex flex-col gap-2.5 rounded-xl p-5"
				>
					<div
						class="flex size-10 items-center justify-center rounded-xl border border-[#ff2b5e]/28 bg-[#ff2b5e]/12 text-[#ff2b5e]"
					>
						<Activity class="size-5" />
					</div>
					<h3 class="text-sm font-bold text-white">Health &amp; Telemetri</h3>
					<p class="text-xs leading-relaxed text-[#9b808b]">
						Pantau CPU, RAM, disk, swap, uptime, dan status proses server Rust secara real-time.
					</p>
				</a>

				<a
					href="/docs"
					class="dxd-card dxd-card-interactive flex flex-col gap-2.5 rounded-xl p-5"
				>
					<div
						class="flex size-10 items-center justify-center rounded-xl border border-[#ff2b5e]/28 bg-[#ff2b5e]/12 text-[#ff2b5e]"
					>
						<KeyRound class="size-5" />
					</div>
					<h3 class="text-sm font-bold text-white">API Key &amp; Autentikasi</h3>
					<p class="text-xs leading-relaxed text-[#9b808b]">
						Kelola API Key pribadi, sesi HttpOnly aman, dan pantau aktivitas penggunaan Anda.
					</p>
				</a>

				<a
					href="/playground"
					class="dxd-card dxd-card-interactive flex flex-col gap-2.5 rounded-xl p-5"
				>
					<div
						class="flex size-10 items-center justify-center rounded-xl border border-[#ff2b5e]/28 bg-[#ff2b5e]/12 text-[#ff2b5e]"
					>
						<Terminal class="size-5" />
					</div>
					<h3 class="text-sm font-bold text-white">Live Playground</h3>
					<p class="text-xs leading-relaxed text-[#9b808b]">
						Uji langsung endpoint server dengan header, parameter, dan payload nyata dari browser.
					</p>
				</a>

				<a
					href="/changelogs"
					class="dxd-card dxd-card-interactive flex flex-col gap-2.5 rounded-xl p-5"
				>
					<div
						class="flex size-10 items-center justify-center rounded-xl border border-[#ff2b5e]/28 bg-[#ff2b5e]/12 text-[#ff2b5e]"
					>
						<BookOpen class="size-5" />
					</div>
					<h3 class="text-sm font-bold text-white">Dokumentasi &amp; Rilis</h3>
					<p class="text-xs leading-relaxed text-[#9b808b]">
						Referensi parameter, contoh JSON, dan riwayat rilis resmi dengan dukungan RSS feed.
					</p>
				</a>
			</div>
		</div>
	</section>
</PublicLayout>
