<script lang="ts">
	import { onMount } from 'svelte';
	import {
		ArrowRight,
		BarChart3,
		Bell,
		Calendar,
		History,
		Layers,
		RotateCcw,
		Rss,
		Tag,
		User
	} from 'lucide-svelte';
	import PublicLayout from '$lib/layouts/PublicLayout.svelte';
	import PageHero from '$lib/components/PageHero.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import SearchInput from '$lib/components/SearchInput.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import MarkdownView from '$lib/components/MarkdownView.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ChangelogCategoryBadge from '$lib/components/user/ChangelogCategoryBadge.svelte';
	import * as Card from '$lib/components/ui/card';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import { ApiError, changelogsApi, resolveAssetUrl } from '$lib/api';
	import { CHANGELOG_CATEGORIES, type ChangelogRecord } from '$lib/types/api';
	import { formatDateId } from '$lib/utils/format';

	const PAGE_SIZE = 6;

	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let changelogs = $state<ChangelogRecord[]>([]);

	let selectedCategory = $state<string>('ALL');
	let search = $state('');
	let currentPage = $state(1);

	const publishedChangelogs = $derived(
		changelogs.filter((cl) => cl.status === 'published')
	);

	const latestRelease = $derived(publishedChangelogs[0] ?? null);

	const categoryCountMap = $derived.by(() => {
		const map = new Map<string, number>();
		for (const cat of CHANGELOG_CATEGORIES) {
			map.set(cat, 0);
		}
		for (const cl of publishedChangelogs) {
			const cat = cl.category?.trim() || 'Lainnya';
			map.set(cat, (map.get(cat) ?? 0) + 1);
		}
		return map;
	});

	const filteredChangelogs = $derived.by(() => {
		const q = search.trim().toLowerCase();
		return publishedChangelogs.filter((cl) => {
			const cat = cl.category?.trim() || 'Lainnya';
			if (selectedCategory !== 'ALL' && cat !== selectedCategory) return false;
			if (!q) return true;
			return (
				cl.version.toLowerCase().includes(q) ||
				cl.title.toLowerCase().includes(q) ||
				cl.summary.toLowerCase().includes(q) ||
				cl.content_markdown.toLowerCase().includes(q) ||
				cat.toLowerCase().includes(q)
			);
		});
	});

	const totalPages = $derived(Math.max(1, Math.ceil(filteredChangelogs.length / PAGE_SIZE)));

	const paginatedChangelogs = $derived.by(() => {
		const safePage = Math.min(currentPage, totalPages);
		const start = (safePage - 1) * PAGE_SIZE;
		return filteredChangelogs.slice(start, start + PAGE_SIZE);
	});

	const hasActiveFilters = $derived(selectedCategory !== 'ALL' || search.trim() !== '');

	$effect(() => {
		void selectedCategory;
		void search;
		currentPage = 1;
	});

	function resetFilters() {
		selectedCategory = 'ALL';
		search = '';
		currentPage = 1;
	}

	async function loadChangelogs() {
		loading = true;
		loadError = null;
		try {
			changelogs = await changelogsApi.listChangelogs();
		} catch (err) {
			loadError =
				err instanceof ApiError
					? err.message
					: 'Gagal memuat riwayat rilis changelog dari server.';
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		loadChangelogs();
	});
</script>

<svelte:head>
	<title>Changelog &amp; Riwayat Rilis — High School DxD Web API</title>
</svelte:head>

<PublicLayout>
	<div class="mx-auto max-w-7xl space-y-6 px-4 py-6 sm:px-6 lg:px-8">
		<!-- Breadcrumb -->
		<nav class="flex items-center gap-1.5 text-xs text-[#9b808b]" aria-label="Breadcrumb">
			<a href="/" class="font-semibold text-[#ff2b5e] hover:underline">Beranda</a>
			<span>/</span>
			<span class="text-[#dac6ce]">Changelog</span>
		</nav>

		<!-- Hero Banner -->
		<PageHero
			eyebrow="Riwayat Rilis"
			title="Changelog &"
			accentTitle="Riwayat Rilis"
			subtitle="Catatan perubahan, pembaruan fitur, peningkatan performa, dan perbaikan keamanan resmi pada High School DxD Web API."
			image="/images/hero-rias.png"
			imageAlt="Rias Gremory — Changelog High School DxD Web API"
		>
			{#snippet badge()}
				{#if latestRelease}
					<Badge variant="outline" class="font-mono">{latestRelease.version}</Badge>
				{/if}
			{/snippet}
			{#snippet actions()}
				<Button
					href="/api/changelogs/rss"
					target="_blank"
					rel="noopener noreferrer"
					variant="outline"
				>
					<Rss class="size-4 text-[#ff2b5e]" />
					<span>RSS Feed</span>
				</Button>
				<Button href="/endpoints" variant="secondary">
					<span>Lihat Endpoint</span>
					<ArrowRight class="size-4" />
				</Button>
			{/snippet}
		</PageHero>

		{#if loading}
			<LoadingState variant="page" />
		{:else if loadError}
			<ErrorState
				title="Gagal Memuat Changelog"
				message={loadError}
				onRetry={loadChangelogs}
			/>
		{:else}
			<!-- Category Filter Pills + Search Bar -->
			<div class="space-y-3">
				<div class="flex flex-wrap items-center gap-2" role="group" aria-label="Filter kategori changelog">
					<button
						type="button"
						onclick={() => (selectedCategory = 'ALL')}
						class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border px-3.5 py-2 text-xs font-semibold transition-all {selectedCategory === 'ALL'
							? 'dxd-btn-crimson border-[#ff2b5e]'
							: 'border-white/12 bg-[#16080e]/90 text-[#c8b2bb] hover:border-[#ff2b5e]/45 hover:text-white'}"
					>
						<Layers class="size-3.5" />
						<span>Semua ({publishedChangelogs.length})</span>
					</button>

					{#each CHANGELOG_CATEGORIES as cat (cat)}
						{@const count = categoryCountMap.get(cat) ?? 0}
						{@const active = selectedCategory === cat}
						<button
							type="button"
							onclick={() => (selectedCategory = cat)}
							class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border px-3.5 py-2 text-xs font-semibold transition-all {active
								? 'dxd-btn-crimson border-[#ff2b5e]'
								: 'border-white/12 bg-[#16080e]/90 text-[#c8b2bb] hover:border-[#ff2b5e]/45 hover:text-white'}"
						>
							<span>{cat}</span>
							<span class="opacity-75">({count})</span>
						</button>
					{/each}
				</div>

				<div class="dxd-card flex flex-col gap-3 rounded-2xl p-3.5 sm:flex-row sm:items-center sm:justify-between">
					<div class="w-full min-w-0 sm:max-w-md">
						<SearchInput
							bind:value={search}
							placeholder="Cari versi, judul rilis, atau catatan perubahan..."
						/>
					</div>
					<div class="flex items-center justify-between gap-3 text-xs text-[#9b808b] sm:justify-end">
						<span>
							<strong class="text-white">{filteredChangelogs.length}</strong> rilis ditemukan
						</span>
						{#if hasActiveFilters}
							<button
								type="button"
								onclick={resetFilters}
								class="inline-flex cursor-pointer items-center gap-1 font-semibold text-[#ff2b5e] hover:underline"
							>
								<RotateCcw class="size-3" />
								<span>Reset</span>
							</button>
						{/if}
					</div>
				</div>
			</div>

			<!-- 2-Column Desktop Layout (Timeline Left + Sticky Sidebar Right) -->
			<div class="grid grid-cols-1 gap-6 lg:grid-cols-12 lg:items-start">
				<!-- LEFT: Vertical Crimson Timeline -->
				<div class="min-w-0 space-y-5 lg:col-span-8">
					{#if filteredChangelogs.length === 0}
						<EmptyState
							icon={History}
							title={hasActiveFilters
								? 'Tidak Ada Changelog yang Cocok'
								: 'Belum Ada Changelog Terpublikasi'}
							description={hasActiveFilters
								? 'Coba ganti kategori atau kata kunci pencarian Anda.'
								: 'Riwayat rilis resmi akan muncul di sini setelah dipublikasikan.'}
						>
							{#snippet action()}
								{#if hasActiveFilters}
									<Button variant="outline" size="sm" onclick={resetFilters}>
										<RotateCcw class="size-3.5" />
										<span>Reset Filter</span>
									</Button>
								{/if}
							{/snippet}
						</EmptyState>
					{:else}
						<div class="relative space-y-5 sm:pl-8">
							<!-- Vertical Crimson Timeline Line -->
							<div
								class="pointer-events-none absolute top-3 bottom-3 left-3 hidden w-0.5 bg-gradient-to-b from-[#ff2b5e] via-[#ff2b5e]/45 to-transparent sm:block"
								aria-hidden="true"
							></div>

							{#each paginatedChangelogs as cl (cl.id)}
								<article class="relative">
									<!-- Glowing Timeline Node -->
									<span
										class="pointer-events-none absolute top-6 -left-[25px] hidden size-3.5 rounded-full border-2 border-[#0b0306] bg-[#ff2b5e] shadow-[0_0_14px_rgba(255,43,94,0.85)] sm:block"
										aria-hidden="true"
									></span>

									<div
										class="dxd-card dxd-card-interactive overflow-hidden rounded-2xl p-4 sm:p-6"
									>
										<div class="flex flex-col gap-5 md:flex-row md:items-start">
											<!-- Text & Markdown Preview -->
											<div class="min-w-0 flex-1 space-y-3">
												<div class="flex flex-wrap items-center gap-2">
													<Badge class="font-mono text-xs">{cl.version}</Badge>
													<span class="inline-flex items-center gap-1 text-xs text-[#9b808b]">
														<Calendar class="size-3.5 text-[#ff2b5e]" />
														{formatDateId(cl.release_date)}
													</span>
													<ChangelogCategoryBadge category={cl.category} />
												</div>

												<div>
													<a
														href={`/changelogs/${cl.id}`}
														class="block text-lg font-extrabold text-white transition-colors hover:text-[#ff2b5e] sm:text-xl"
													>
														{cl.title}
													</a>
													{#if cl.summary}
														<p class="mt-1.5 text-xs leading-relaxed text-[#dac6ce] sm:text-sm">
															{cl.summary}
														</p>
													{/if}
												</div>

												{#if cl.content_markdown.trim()}
													<div
														class="relative max-h-44 overflow-hidden rounded-xl border border-[#ff2b5e]/16 bg-[#0d0408]/70 p-3.5"
													>
														<MarkdownView
															content={cl.content_markdown}
															class="text-xs sm:text-[13px]"
														/>
														<div
															class="pointer-events-none absolute inset-x-0 bottom-0 h-10 bg-gradient-to-t from-[#0d0408] to-transparent"
														></div>
													</div>
												{/if}

												<div
													class="flex flex-wrap items-center justify-between gap-3 pt-1 text-xs"
												>
													<span class="inline-flex items-center gap-1.5 text-[#9b808b]">
														<User class="size-3.5 text-[#ff2b5e]" />
														<span>Oleh <strong class="text-[#dac6ce]">{cl.created_by}</strong></span>
													</span>
													<Button href={`/changelogs/${cl.id}`} size="sm">
														<span>Lihat Detail</span>
														<ArrowRight class="size-3.5" />
													</Button>
												</div>
											</div>

											<!-- HD Cover Thumbnail -->
											<a
												href={`/changelogs/${cl.id}`}
												class="group block shrink-0 overflow-hidden rounded-xl border border-[#ff2b5e]/28 bg-[#0f0509] md:w-52 lg:w-56"
											>
												<img
													src={resolveAssetUrl(cl.cover_image, '/images/cover-rias.png')}
													alt={cl.title}
													class="aspect-[16/10] w-full object-cover transition-transform duration-300 group-hover:scale-105 md:aspect-[4/3]"
												/>
											</a>
										</div>
									</div>
								</article>
							{/each}
						</div>

						{#if filteredChangelogs.length > PAGE_SIZE}
							<Pagination
								page={currentPage}
								totalItems={filteredChangelogs.length}
								pageSize={PAGE_SIZE}
								onPageChange={(p) => (currentPage = p)}
							/>
						{/if}
					{/if}
				</div>

				<!-- RIGHT: Sticky Sidebar -->
				<aside class="space-y-4 lg:sticky lg:top-20 lg:col-span-4">
					<!-- Card 1: Versi Saat Ini -->
					<Card.Root>
						<Card.Header class="pb-3">
							<Card.Title class="flex items-center gap-2 text-sm font-bold">
								<Tag class="size-4 text-[#ff2b5e]" />
								<span>Versi Saat Ini</span>
							</Card.Title>
						</Card.Header>
						<Card.Content>
							{#if latestRelease}
								<div class="space-y-2.5">
									<div class="flex flex-wrap items-center gap-2.5">
										<span class="font-mono text-2xl font-extrabold text-white">
											{latestRelease.version}
										</span>
										<StatusBadge status={latestRelease.status} label="Published" dot />
									</div>
									<p class="text-xs text-[#9b808b]">
										Dirilis pada
										<strong class="text-[#dac6ce]">
											{formatDateId(latestRelease.release_date, { longMonth: true })}
										</strong>
									</p>
									<p class="line-clamp-2 text-xs text-[#b99fa9]">
										{latestRelease.title}
									</p>
									<Button
										href={`/changelogs/${latestRelease.id}`}
										variant="outline"
										size="sm"
										class="w-full"
									>
										<span>Baca Catatan Rilis</span>
										<ArrowRight class="size-3.5" />
									</Button>
								</div>
							{:else}
								<p class="text-xs text-[#9b808b]">Belum ada rilis yang dipublikasikan.</p>
							{/if}
						</Card.Content>
					</Card.Root>

					<!-- Card 2: Ringkasan Perubahan (Real Counts per Category) -->
					<Card.Root>
						<Card.Header class="pb-3">
							<Card.Title class="flex items-center gap-2 text-sm font-bold">
								<BarChart3 class="size-4 text-[#ff2b5e]" />
								<span>Ringkasan Perubahan</span>
							</Card.Title>
						</Card.Header>
						<Card.Content class="space-y-1.5">
							{#each CHANGELOG_CATEGORIES as cat (cat)}
								{@const count = categoryCountMap.get(cat) ?? 0}
								{@const active = selectedCategory === cat}
								<button
									type="button"
									onclick={() =>
										(selectedCategory = selectedCategory === cat ? 'ALL' : cat)}
									class="flex w-full cursor-pointer items-center justify-between rounded-lg px-2.5 py-2 text-xs transition-colors {active
										? 'bg-[#ff2b5e]/20 text-white'
										: 'text-[#dac6ce] hover:bg-white/5 hover:text-white'}"
								>
									<ChangelogCategoryBadge category={cat} />
									<span class="font-mono font-bold text-[#fda4af]">
										{count}
									</span>
								</button>
							{/each}
						</Card.Content>
					</Card.Root>

					<!-- Card 3: Riwayat Versi Quick Jump -->
					<Card.Root>
						<Card.Header class="pb-3">
							<Card.Title class="flex items-center gap-2 text-sm font-bold">
								<History class="size-4 text-[#ff2b5e]" />
								<span>Riwayat Versi</span>
							</Card.Title>
						</Card.Header>
						<Card.Content>
							{#if publishedChangelogs.length === 0}
								<p class="text-xs text-[#9b808b]">Belum ada riwayat versi.</p>
							{:else}
								<div class="space-y-2">
									{#each publishedChangelogs.slice(0, 8) as cl (cl.id)}
										<a
											href={`/changelogs/${cl.id}`}
											class="flex items-center justify-between gap-2 rounded-lg border border-white/8 bg-[#11050a]/85 px-3 py-2 text-xs no-underline transition-colors hover:border-[#ff2b5e]/45"
										>
											<div class="min-w-0">
												<span class="font-mono font-bold text-[#fda4af]">
													{cl.version}
												</span>
												<p class="truncate text-[11px] text-[#9b808b]">
													{formatDateId(cl.release_date)}
												</p>
											</div>
											<Badge variant="secondary" class="shrink-0 text-[10px]">
												{cl.category}
											</Badge>
										</a>
									{/each}
								</div>
							{/if}
						</Card.Content>
					</Card.Root>

					<!-- Card 4: RSS Feed -->
					<Card.Root>
						<Card.Header class="pb-3">
							<Card.Title class="flex items-center gap-2 text-sm font-bold">
								<Bell class="size-4 text-[#ff2b5e]" />
								<span>Ikuti Pembaruan</span>
							</Card.Title>
							<Card.Description>
								Berlangganan RSS Feed XML resmi agar selalu mendapatkan notifikasi setiap rilis baru.
							</Card.Description>
						</Card.Header>
						<Card.Content>
							<Button
								href="/api/changelogs/rss"
								target="_blank"
								rel="noopener noreferrer"
								variant="outline"
								class="w-full"
							>
								<Rss class="size-4 text-[#ff2b5e]" />
								<span>Buka RSS Feed</span>
							</Button>
						</Card.Content>
					</Card.Root>
				</aside>
			</div>
		{/if}
	</div>
</PublicLayout>
