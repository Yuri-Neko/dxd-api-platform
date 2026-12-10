<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import { Clock, RefreshCw, ScrollText, User } from 'lucide-svelte';
	import { adminApi, ApiError } from '$lib/api';
	import type { RequestLogRecord } from '$lib/types/api';
	import PageHero from '$lib/components/PageHero.svelte';
	import SearchInput from '$lib/components/SearchInput.svelte';
	import MethodBadge from '$lib/components/MethodBadge.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Switch } from '$lib/components/ui/switch';
	import * as Select from '$lib/components/ui/select';
	import * as Table from '$lib/components/ui/table';
	import { toast } from '$lib/components/ui/sonner';
	import { formatBytes, formatDateTimeId, formatNumberId, httpStatusCategory } from '$lib/utils/format';

	let logs = $state<RequestLogRecord[]>([]);
	let loading = $state(true);
	let refreshing = $state(false);
	let errorMessage = $state('');

	let searchQuery = $state('');
	let limit = $state<number>(100);
	let statusFilter = $state<'all' | '2xx' | '4xx' | '5xx'>('all');
	let autoRefresh = $state(false);
	let currentPage = $state(1);
	const pageSize = 20;

	let lastFetchedAt = $state<Date | null>(null);
	let hasMounted = $state(false);
	let lastUrlQuery = '';
	let searchDebounce: ReturnType<typeof setTimeout> | null = null;

	async function loadLogs(opts: { silent?: boolean; manual?: boolean; qOverride?: string } = {}) {
		if (!opts.silent) {
			if (logs.length === 0) loading = true;
			else refreshing = true;
		}
		errorMessage = '';
		const activeQ = (opts.qOverride ?? searchQuery).trim();
		try {
			logs = await adminApi.listAdminLogs({
				limit,
				q: activeQ || undefined
			});
			lastFetchedAt = new Date();
			if (opts.manual) {
				toast.success('Log permintaan berhasil diperbarui.');
			}
		} catch (err) {
			const msg =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat log permintaan.';
			errorMessage = msg;
			if (opts.manual) toast.error(msg);
		} finally {
			loading = false;
			refreshing = false;
		}
	}

	onMount(() => {
		const initialQ = page.url.searchParams.get('q') ?? '';
		lastUrlQuery = initialQ;
		if (initialQ) {
			searchQuery = initialQ;
		}
		loadLogs({ qOverride: initialQ }).finally(() => {
			hasMounted = true;
		});
		return () => {
			if (searchDebounce) clearTimeout(searchDebounce);
		};
	});

	// Sync when topbar search navigates to /admin/logs?q=...
	$effect(() => {
		const urlQ = page.url.searchParams.get('q') ?? '';
		if (hasMounted && urlQ !== lastUrlQuery) {
			lastUrlQuery = urlQ;
			searchQuery = urlQ;
			currentPage = 1;
			loadLogs({ qOverride: urlQ });
		}
	});

	// Debounced server search when user types in search input
	$effect(() => {
		const q = searchQuery;
		if (!hasMounted) return;
		if (searchDebounce) clearTimeout(searchDebounce);
		searchDebounce = setTimeout(() => {
			currentPage = 1;
			loadLogs({ qOverride: q });
		}, 320);
	});

	// Auto-refresh interval (10 seconds) with clean cleanup
	$effect(() => {
		if (!autoRefresh) return;
		const timer = setInterval(() => {
			loadLogs({ silent: true });
		}, 10_000);
		return () => clearInterval(timer);
	});

	function handleLimitChange() {
		currentPage = 1;
		loadLogs();
	}

	const filteredLogs = $derived.by(() => {
		if (statusFilter === 'all') return logs;
		return logs.filter((r) => httpStatusCategory(r.status_code) === statusFilter);
	});

	const paginatedLogs = $derived.by(() => {
		const start = (currentPage - 1) * pageSize;
		return filteredLogs.slice(start, start + pageSize);
	});

	$effect(() => {
		const maxPage = Math.max(1, Math.ceil(filteredLogs.length / pageSize));
		if (currentPage > maxPage) {
			currentPage = maxPage;
		}
	});

	const summaryStats = $derived.by(() => {
		const total = filteredLogs.length;
		let ok = 0;
		let err4xx = 0;
		let err5xx = 0;
		let durSum = 0;
		for (const r of filteredLogs) {
			const cat = httpStatusCategory(r.status_code);
			if (cat === '2xx') ok += 1;
			else if (cat === '4xx') err4xx += 1;
			else if (cat === '5xx') err5xx += 1;
			durSum += r.duration_ms || 0;
		}
		return {
			total,
			ok,
			err4xx,
			err5xx,
			avgMs: total > 0 ? Math.round(durSum / total) : 0
		};
	});
</script>

<svelte:head>
	<title>Statistik & Request Log — Admin High School DxD API</title>
</svelte:head>

<div class="space-y-6">
	<PageHero
		eyebrow="Admin / Audit Trafik"
		title="Statistik &"
		accentTitle="Request Log"
		subtitle="Inspeksi log permintaan API real-time, status HTTP, durasi respons, dan ukuran payload keluar."
		image="/images/hero-rias.png"
	>
		{#snippet badge()}
			{#if autoRefresh}
				<StatusBadge status="online" label="Auto-refresh 10d" dot={true} />
			{/if}
		{/snippet}
		{#snippet actions()}
			<Button
				variant="outline"
				size="sm"
				onclick={() => loadLogs({ manual: true })}
				disabled={loading || refreshing}
			>
				<RefreshCw class="size-3.5 {refreshing ? 'animate-spin' : ''}" />
				Refresh
			</Button>

			<label
				class="inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border border-white/12 bg-[#16080e]/90 px-3 text-xs font-medium text-[#e2ced6]"
			>
				<Switch bind:checked={autoRefresh} aria-label="Auto-refresh setiap 10 detik" />
				<span>Auto-refresh (10d)</span>
			</label>
		{/snippet}
	</PageHero>

	<!-- Filter Bar -->
	<div class="dxd-card rounded-2xl p-4 space-y-3">
		<div class="grid grid-cols-1 gap-3 md:grid-cols-12">
			<div class="md:col-span-6">
				<SearchInput
					bind:value={searchQuery}
					placeholder="Filter path, user, metode, atau kode status..."
					onSubmit={() => {
						currentPage = 1;
						loadLogs();
					}}
				/>
			</div>

			<div class="md:col-span-3">
				<Select.NativeSelect
					bind:value={limit}
					onchange={handleLimitChange}
					aria-label="Batas jumlah log dari server"
				>
					<option value={25}>Batas: 25 Log</option>
					<option value={50}>Batas: 50 Log</option>
					<option value={100}>Batas: 100 Log</option>
					<option value={200}>Batas: 200 Log</option>
				</Select.NativeSelect>
			</div>

			<div class="flex flex-wrap items-center gap-1.5 md:col-span-3 md:justify-end">
				{#each ['all', '2xx', '4xx', '5xx'] as st (st)}
					{@const active = statusFilter === st}
					<button
						type="button"
						onclick={() => {
							statusFilter = st as 'all' | '2xx' | '4xx' | '5xx';
							currentPage = 1;
						}}
						class="h-10 cursor-pointer rounded-lg border px-3 text-xs font-semibold transition-all {active
							? 'dxd-btn-crimson border-[#ff2b5e]/50 text-white'
							: 'border-white/12 bg-[#160b10] text-[#c8b2bb] hover:border-[#ff2b5e]/45 hover:text-white'}"
					>
						{st === 'all' ? 'Semua' : st}
					</button>
				{/each}
			</div>
		</div>

		<!-- Real Computed Summary Bar from fetched logs -->
		<div class="flex flex-wrap items-center justify-between gap-2 border-t border-white/8 pt-3 text-xs text-[#9b808b]">
			<div class="flex flex-wrap items-center gap-3">
				<span>Ditampilkan: <strong class="font-mono text-white">{formatNumberId(summaryStats.total)}</strong></span>
				<span class="text-emerald-400">2xx: <strong class="font-mono">{formatNumberId(summaryStats.ok)}</strong></span>
				<span class="text-amber-300">4xx: <strong class="font-mono">{formatNumberId(summaryStats.err4xx)}</strong></span>
				<span class="text-rose-300">5xx: <strong class="font-mono">{formatNumberId(summaryStats.err5xx)}</strong></span>
				<span>Rata-rata: <strong class="font-mono text-white">{summaryStats.avgMs} ms</strong></span>
			</div>
			<div class="flex items-center gap-2">
				<Button
					variant="ghost"
					size="sm"
					class="h-7 px-2 text-xs"
					onclick={() => {
						currentPage = 1;
						loadLogs();
					}}
				>
					Terapkan Pencarian
				</Button>
				{#if lastFetchedAt}
					<span class="inline-flex items-center gap-1 text-[11px] text-[#7c646e]">
						<Clock class="size-3" />
						{formatDateTimeId(lastFetchedAt)}
					</span>
				{/if}
			</div>
		</div>
	</div>

	{#if loading && logs.length === 0}
		<LoadingState variant="table" count={8} />
	{:else if errorMessage && logs.length === 0}
		<ErrorState message={errorMessage} onRetry={() => loadLogs()} />
	{:else if filteredLogs.length === 0}
		<EmptyState
			icon={ScrollText}
			title="Belum Ada Request Log"
			description={searchQuery || statusFilter !== 'all'
				? 'Tidak ditemukan log permintaan yang sesuai dengan filter.'
				: 'Log permintaan ke endpoint API akan muncul otomatis di sini.'}
		>
			{#snippet action()}
				{#if searchQuery || statusFilter !== 'all'}
					<Button
						variant="outline"
						size="sm"
						onclick={() => {
							searchQuery = '';
							statusFilter = 'all';
							currentPage = 1;
							loadLogs();
						}}
					>
						Reset Filter
					</Button>
				{/if}
			{/snippet}
		</EmptyState>
	{:else}
		<!-- Mobile Stacked Cards (< md) -->
		<div class="space-y-2.5 md:hidden">
			{#each paginatedLogs as r (r.id)}
				<div class="dxd-card rounded-xl p-3.5 space-y-2">
					<div class="flex items-center justify-between gap-2">
						<div class="flex items-center gap-2">
							<MethodBadge method={r.method} />
							<StatusBadge status={r.status_code} />
						</div>
						<div class="font-mono text-[11px] text-[#9b808b]">
							{r.duration_ms} ms • {formatBytes(r.bytes_sent)}
						</div>
					</div>
					<p class="break-all font-mono text-xs text-white">{r.endpoint}</p>
					<div class="flex items-center justify-between gap-2 text-[11px] text-[#9b808b]">
						<span class="inline-flex items-center gap-1 truncate">
							<User class="size-3 shrink-0" /> {r.username}
						</span>
						<span class="shrink-0">{formatDateTimeId(r.timestamp)}</span>
					</div>
				</div>
			{/each}
		</div>

		<!-- Desktop Table (>= md) -->
		<div class="dxd-card hidden rounded-2xl p-4 md:block">
			<Table.Root>
				<Table.Header>
					<Table.Row>
						<Table.Head>Waktu</Table.Head>
						<Table.Head>Metode</Table.Head>
						<Table.Head>Endpoint</Table.Head>
						<Table.Head>User</Table.Head>
						<Table.Head>Status</Table.Head>
						<Table.Head class="text-right">Durasi</Table.Head>
						<Table.Head class="text-right">Ukuran</Table.Head>
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each paginatedLogs as r (r.id)}
						<Table.Row>
							<Table.Cell class="whitespace-nowrap text-xs text-[#9b808b]">
								{formatDateTimeId(r.timestamp)}
							</Table.Cell>
							<Table.Cell>
								<MethodBadge method={r.method} />
							</Table.Cell>
							<Table.Cell class="max-w-[280px] truncate font-mono text-xs text-white" title={r.endpoint}>
								{r.endpoint}
							</Table.Cell>
							<Table.Cell class="whitespace-nowrap text-xs text-[#dac6ce]">
								<span class="inline-flex items-center gap-1.5">
									<User class="size-3.5 text-[#9b808b]" />
									{r.username}
								</span>
							</Table.Cell>
							<Table.Cell>
								<StatusBadge status={r.status_code} />
							</Table.Cell>
							<Table.Cell class="whitespace-nowrap text-right font-mono text-xs text-[#dac6ce]">
								{r.duration_ms} ms
							</Table.Cell>
							<Table.Cell class="whitespace-nowrap text-right font-mono text-xs text-[#9b808b]">
								{formatBytes(r.bytes_sent)}
							</Table.Cell>
						</Table.Row>
					{/each}
				</Table.Body>
			</Table.Root>
		</div>

		<Pagination
			page={currentPage}
			totalItems={filteredLogs.length}
			{pageSize}
			onPageChange={(p) => (currentPage = p)}
		/>
	{/if}
</div>
