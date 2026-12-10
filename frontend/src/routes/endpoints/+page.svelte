<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import {
		ArrowRight,
		Check,
		ChevronDown,
		ChevronUp,
		Code2,
		Copy,
		FolderKanban,
		Layers,
		List,
		Lock,
		Play,
		RotateCcw,
		Terminal,
		Unlock
	} from 'lucide-svelte';
	import PublicLayout from '$lib/layouts/PublicLayout.svelte';
	import PageHero from '$lib/components/PageHero.svelte';
	import MethodBadge from '$lib/components/MethodBadge.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import SearchInput from '$lib/components/SearchInput.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import * as Select from '$lib/components/ui/select';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import { toast } from '$lib/components/ui/sonner';
	import { ApiError, docsApi } from '$lib/api';
	import type { EndpointRecord } from '$lib/types/api';

	const PAGE_SIZE = 8;
	const METHODS = ['ALL', 'GET', 'POST', 'PUT', 'PATCH', 'DELETE'] as const;

	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let endpoints = $state<EndpointRecord[]>([]);

	// Filters
	let search = $state('');
	let selectedCategory = $state('ALL');
	let selectedMethod = $state('ALL');
	let selectedAuth = $state<'ALL' | 'public' | 'auth'>('ALL');
	let viewMode = $state<'grouped' | 'list'>('grouped');
	let currentPage = $state(1);

	// Collapsed state per category in grouped accordion mode
	let collapsedCategories = $state<Record<string, boolean>>({});
	let copiedEndpointId = $state<number | null>(null);

	const categoryCounts = $derived.by(() => {
		const counts = new Map<string, number>();
		for (const ep of endpoints) {
			const cat = ep.category?.trim() || 'Umum';
			counts.set(cat, (counts.get(cat) ?? 0) + 1);
		}
		return Array.from(counts.entries())
			.map(([name, count]) => ({ name, count }))
			.sort((a, b) => a.name.localeCompare(b.name, 'id'));
	});

	const filteredEndpoints = $derived.by(() => {
		const q = search.trim().toLowerCase();
		return endpoints.filter((ep) => {
			const cat = ep.category?.trim() || 'Umum';
			if (selectedCategory !== 'ALL' && cat !== selectedCategory) return false;
			if (selectedMethod !== 'ALL' && ep.method.toUpperCase() !== selectedMethod) return false;
			if (selectedAuth === 'public' && ep.auth_required) return false;
			if (selectedAuth === 'auth' && !ep.auth_required) return false;
			if (!q) return true;
			return (
				ep.path.toLowerCase().includes(q) ||
				ep.summary.toLowerCase().includes(q) ||
				ep.description.toLowerCase().includes(q) ||
				cat.toLowerCase().includes(q) ||
				ep.method.toLowerCase().includes(q)
			);
		});
	});

	const groupedEndpoints = $derived.by(() => {
		const map = new Map<string, EndpointRecord[]>();
		for (const ep of filteredEndpoints) {
			const cat = ep.category?.trim() || 'Umum';
			const arr = map.get(cat) ?? [];
			arr.push(ep);
			map.set(cat, arr);
		}
		return Array.from(map.entries())
			.map(([category, items]) => ({ category, items }))
			.sort((a, b) => a.category.localeCompare(b.category, 'id'));
	});

	const totalPages = $derived(Math.max(1, Math.ceil(filteredEndpoints.length / PAGE_SIZE)));

	const paginatedEndpoints = $derived.by(() => {
		const safePage = Math.min(currentPage, totalPages);
		const start = (safePage - 1) * PAGE_SIZE;
		return filteredEndpoints.slice(start, start + PAGE_SIZE);
	});

	const hasActiveFilters = $derived(
		search.trim() !== '' ||
			selectedCategory !== 'ALL' ||
			selectedMethod !== 'ALL' ||
			selectedAuth !== 'ALL'
	);

	// Reset page to 1 when filters change
	$effect(() => {
		void search;
		void selectedCategory;
		void selectedMethod;
		void selectedAuth;
		currentPage = 1;
	});

	function resetFilters() {
		search = '';
		selectedCategory = 'ALL';
		selectedMethod = 'ALL';
		selectedAuth = 'ALL';
		currentPage = 1;
	}

	function toggleCategoryCollapse(category: string) {
		collapsedCategories = {
			...collapsedCategories,
			[category]: !collapsedCategories[category]
		};
	}

	async function copyEndpointPath(ep: EndpointRecord) {
		try {
			await navigator.clipboard.writeText(ep.path);
			copiedEndpointId = ep.id;
			toast.success(`Path ${ep.path} disalin ke clipboard.`);
			setTimeout(() => {
				if (copiedEndpointId === ep.id) copiedEndpointId = null;
			}, 1600);
		} catch {
			toast.error('Gagal menyalin path endpoint.');
		}
	}

	async function loadEndpoints() {
		loading = true;
		loadError = null;
		try {
			endpoints = await docsApi.listEndpoints();
		} catch (err) {
			loadError =
				err instanceof ApiError
					? err.message
					: 'Gagal memuat daftar endpoint dari server Rust.';
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		const initialQ = page.url.searchParams.get('q');
		if (initialQ) {
			search = initialQ;
		}
		loadEndpoints();
	});
</script>

<svelte:head>
	<title>Dokumentasi Endpoint API — High School DxD Web API</title>
</svelte:head>

<PublicLayout>
	<div class="mx-auto max-w-7xl space-y-6 px-4 py-6 sm:px-6 lg:px-8">
		<!-- Breadcrumb -->
		<nav class="flex items-center gap-1.5 text-xs text-[#9b808b]" aria-label="Breadcrumb">
			<a href="/" class="font-semibold text-[#ff2b5e] hover:underline">Beranda</a>
			<span>/</span>
			<span class="text-[#dac6ce]">Endpoint</span>
		</nav>

		<!-- Hero Banner with Akeno artwork -->
		<PageHero
			eyebrow="API Reference"
			title="Dokumentasi"
			accentTitle="Endpoint API"
			subtitle="Referensi lengkap seluruh endpoint REST publik dan terautentikasi yang tersedia di High School DxD Web API, lengkap dengan parameter, header, dan contoh respons."
			image="/images/hero-akeno.png"
			imageAlt="Akeno Himejima — Dokumentasi Endpoint API"
		>
			{#snippet badge()}
				{#if !loading}
					<Badge variant="outline" class="font-mono">
						{endpoints.length} Endpoint
					</Badge>
				{/if}
			{/snippet}
			{#snippet actions()}
				<Button href="/playground">
					<Terminal class="size-4" />
					<span>Buka Playground</span>
					<ArrowRight class="size-4" />
				</Button>
				<Button href="/docs" variant="outline">
					<Code2 class="size-4" />
					<span>Dashboard Developer</span>
				</Button>
			{/snippet}
		</PageHero>

		{#if loading}
			<LoadingState variant="table" count={6} />
		{:else if loadError}
			<ErrorState
				title="Gagal Memuat Katalog Endpoint"
				message={loadError}
				onRetry={loadEndpoints}
			/>
		{:else if endpoints.length === 0}
			<EmptyState
				icon={Code2}
				title="Belum Ada Endpoint Terdaftar"
				description="Katalog endpoint saat ini kosong di database server."
			/>
		{:else}
			<!-- Dynamic Category Filter Pills with Real Counts -->
			<div class="flex flex-wrap items-center gap-2" role="group" aria-label="Filter kategori">
				<button
					type="button"
					onclick={() => (selectedCategory = 'ALL')}
					class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border px-3.5 py-2 text-xs font-semibold transition-all {selectedCategory === 'ALL'
						? 'dxd-btn-crimson border-[#ff2b5e]'
						: 'border-white/12 bg-[#16080e]/90 text-[#c8b2bb] hover:border-[#ff2b5e]/45 hover:text-white'}"
				>
					<Layers class="size-3.5" />
					<span>Semua ({endpoints.length})</span>
				</button>

				{#each categoryCounts as cat (cat.name)}
					{@const active = selectedCategory === cat.name}
					<button
						type="button"
						onclick={() => (selectedCategory = cat.name)}
						class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border px-3.5 py-2 text-xs font-semibold transition-all {active
							? 'dxd-btn-crimson border-[#ff2b5e]'
							: 'border-white/12 bg-[#16080e]/90 text-[#c8b2bb] hover:border-[#ff2b5e]/45 hover:text-white'}"
					>
						<span>{cat.name}</span>
						<span class="opacity-80">({cat.count})</span>
					</button>
				{/each}
			</div>

			<!-- Filter Toolbar: Search + Method + Auth + View Mode Toggle -->
			<div class="dxd-card flex flex-col gap-3 rounded-2xl p-4">
				<div class="flex flex-col gap-3 lg:flex-row lg:items-center">
					<div class="min-w-0 flex-1">
						<SearchInput
							bind:value={search}
							placeholder="Cari path, ringkasan, deskripsi, atau kategori endpoint..."
						/>
					</div>

					<div class="grid grid-cols-2 gap-2.5 sm:flex sm:flex-wrap sm:items-center">
						<Select.NativeSelect
							bind:value={selectedMethod}
							aria-label="Filter metode HTTP"
							class="w-full sm:w-44"
						>
							{#each METHODS as m (m)}
								<option value={m}>{m === 'ALL' ? 'Semua Metode' : m}</option>
							{/each}
						</Select.NativeSelect>

						<Select.NativeSelect
							bind:value={selectedAuth}
							aria-label="Filter autentikasi"
							class="w-full sm:w-44"
						>
							<option value="ALL">Semua Akses</option>
							<option value="public">Publik</option>
							<option value="auth">Wajib Auth</option>
						</Select.NativeSelect>

						<!-- View Mode Toggle -->
						<div
							class="col-span-2 inline-flex rounded-xl border border-white/12 bg-[#11050a] p-1 sm:col-span-1"
							role="group"
							aria-label="Mode tampilan"
						>
							<button
								type="button"
								onclick={() => (viewMode = 'grouped')}
								class="inline-flex flex-1 cursor-pointer items-center justify-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold whitespace-nowrap transition-all {viewMode === 'grouped'
									? 'dxd-btn-crimson text-white'
									: 'text-[#9b808b] hover:text-white'}"
							>
								<FolderKanban class="size-3.5" />
								<span>Grup Kategori</span>
							</button>
							<button
								type="button"
								onclick={() => (viewMode = 'list')}
								class="inline-flex flex-1 cursor-pointer items-center justify-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold whitespace-nowrap transition-all {viewMode === 'list'
									? 'dxd-btn-crimson text-white'
									: 'text-[#9b808b] hover:text-white'}"
							>
								<List class="size-3.5" />
								<span>Daftar Paginasi</span>
							</button>
						</div>
					</div>
				</div>

				<div class="flex flex-wrap items-center justify-between gap-2 text-xs text-[#9b808b]">
					<span>
						Menampilkan <strong class="text-white">{filteredEndpoints.length}</strong> dari
						<strong class="text-white">{endpoints.length}</strong> endpoint
					</span>
					{#if hasActiveFilters}
						<button
							type="button"
							onclick={resetFilters}
							class="inline-flex cursor-pointer items-center gap-1 font-semibold text-[#ff2b5e] hover:underline"
						>
							<RotateCcw class="size-3" />
							<span>Reset Filter</span>
						</button>
					{/if}
				</div>
			</div>

			<!-- Filtered Results -->
			{#if filteredEndpoints.length === 0}
				<EmptyState
					icon={Code2}
					title="Tidak Ada Endpoint yang Cocok"
					description="Coba ubah kata kunci pencarian atau hapus sebagian filter metode dan autentikasi."
				>
					{#snippet action()}
						<Button variant="outline" size="sm" onclick={resetFilters}>
							<RotateCcw class="size-3.5" />
							<span>Reset Filter</span>
						</Button>
					{/snippet}
				</EmptyState>
			{:else if viewMode === 'grouped'}
				<!-- Grouped Category Accordions (Matching Reference Mockup) -->
				<div class="space-y-4">
					{#each groupedEndpoints as group (group.category)}
						{@const isCollapsed = Boolean(collapsedCategories[group.category])}
						<section class="dxd-card overflow-hidden rounded-2xl">
							<button
								type="button"
								onclick={() => toggleCategoryCollapse(group.category)}
								aria-expanded={!isCollapsed}
								class="flex w-full cursor-pointer items-center justify-between gap-3 border-b border-[#ff2b5e]/16 bg-[#18070f]/70 px-4 py-4 text-left transition-colors hover:bg-[#1f0913]/80 sm:px-5"
							>
								<div class="flex min-w-0 items-center gap-3">
									<div
										class="flex size-9 shrink-0 items-center justify-center rounded-xl border border-[#ff2b5e]/35 bg-[#ff2b5e]/12 text-[#ff2b5e]"
									>
										<Layers class="size-4" />
									</div>
									<div class="min-w-0">
										<h2 class="truncate text-base font-bold text-white">
											{group.category}
										</h2>
										<p class="text-xs text-[#9b808b]">
											Endpoint kategori {group.category} pada High School DxD Web API.
										</p>
									</div>
								</div>

								<div class="flex shrink-0 items-center gap-2.5">
									<Badge>{group.items.length} Endpoint</Badge>
									{#if isCollapsed}
										<ChevronDown class="size-4 text-[#9b808b]" />
									{:else}
										<ChevronUp class="size-4 text-[#9b808b]" />
									{/if}
								</div>
							</button>

							{#if !isCollapsed}
								<div class="divide-y divide-[#ff2b5e]/12">
									{#each group.items as ep (ep.id)}
										<div
											class="flex flex-col gap-3 px-4 py-3.5 transition-colors hover:bg-[#ff2b5e]/[0.04] sm:px-5 lg:flex-row lg:items-center lg:justify-between"
										>
											<div class="min-w-0 flex-1 space-y-1.5">
												<div class="flex flex-wrap items-center gap-2">
													<MethodBadge method={ep.method} />
													<a
														href={`/endpoints/${ep.id}`}
														class="break-all font-mono text-xs font-semibold text-white transition-colors hover:text-[#ff2b5e] sm:text-sm"
													>
														{ep.path}
													</a>
													<StatusBadge status={ep.status} />
													{#if ep.auth_required}
														<Badge variant="warning" class="text-[10px]">
															<Lock class="size-2.5" />
															Wajib Auth
														</Badge>
													{:else}
														<Badge variant="secondary" class="text-[10px]">
															<Unlock class="size-2.5" />
															Publik
														</Badge>
													{/if}
												</div>
												<p class="text-xs text-[#b99fa9] sm:text-sm">
													{ep.summary}
												</p>
											</div>

											<div class="flex shrink-0 flex-wrap items-center gap-2">
												<Button
													variant="ghost"
													size="icon"
													class="size-8"
													onclick={() => copyEndpointPath(ep)}
													title="Salin path"
													aria-label={`Salin path ${ep.path}`}
												>
													{#if copiedEndpointId === ep.id}
														<Check class="size-3.5 text-emerald-400" />
													{:else}
														<Copy class="size-3.5" />
													{/if}
												</Button>
												<Button href={`/endpoints/${ep.id}`} variant="outline" size="sm">
													<span>Detail</span>
													<ArrowRight class="size-3.5" />
												</Button>
												<Button href={`/playground?endpoint=${ep.id}`} size="sm">
													<Play class="size-3" />
													<span>Coba</span>
												</Button>
											</div>
										</div>
									{/each}
								</div>
							{/if}
						</section>
					{/each}
				</div>
			{:else}
				<!-- Paginated Flat Card List -->
				<div class="space-y-3">
					{#each paginatedEndpoints as ep (ep.id)}
						<article
							class="dxd-card dxd-card-interactive flex flex-col gap-3 rounded-2xl p-4 sm:p-5 lg:flex-row lg:items-center lg:justify-between"
						>
							<div class="min-w-0 flex-1 space-y-2">
								<div class="flex flex-wrap items-center gap-2">
									<MethodBadge method={ep.method} />
									<a
										href={`/endpoints/${ep.id}`}
										class="break-all font-mono text-sm font-bold text-white transition-colors hover:text-[#ff2b5e]"
									>
										{ep.path}
									</a>
									<StatusBadge status={ep.status} />
									<Badge variant="outline">{ep.category}</Badge>
									{#if ep.auth_required}
										<Badge variant="warning" class="text-[10px]">
											<Lock class="size-2.5" />
											Wajib Auth
										</Badge>
									{:else}
										<Badge variant="secondary" class="text-[10px]">
											<Unlock class="size-2.5" />
											Publik
										</Badge>
									{/if}
								</div>

								<p class="text-sm font-semibold text-[#f3e4ea]">{ep.summary}</p>
								{#if ep.description}
									<p class="line-clamp-2 text-xs leading-relaxed text-[#9b808b]">
										{ep.description}
									</p>
								{/if}
							</div>

							<div class="flex shrink-0 flex-wrap items-center gap-2">
								<Button
									variant="ghost"
									size="icon"
									class="size-8"
									onclick={() => copyEndpointPath(ep)}
									title="Salin path"
									aria-label={`Salin path ${ep.path}`}
								>
									{#if copiedEndpointId === ep.id}
										<Check class="size-3.5 text-emerald-400" />
									{:else}
										<Copy class="size-3.5" />
									{/if}
								</Button>
								<Button href={`/endpoints/${ep.id}`} variant="outline" size="sm">
									<span>Detail</span>
									<ArrowRight class="size-3.5" />
								</Button>
								<Button href={`/playground?endpoint=${ep.id}`} size="sm">
									<Play class="size-3" />
									<span>Coba</span>
								</Button>
							</div>
						</article>
					{/each}

					<Pagination
						page={currentPage}
						totalItems={filteredEndpoints.length}
						pageSize={PAGE_SIZE}
						onPageChange={(p) => (currentPage = p)}
					/>
				</div>
			{/if}
		{/if}
	</div>
</PublicLayout>
