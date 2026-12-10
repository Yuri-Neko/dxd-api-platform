<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Activity,
		Clock,
		Cpu,
		HardDrive,
		MemoryStick,
		RefreshCw,
		Server,
		Terminal
	} from 'lucide-svelte';
	import { ApiError, statsApi } from '$lib/api';
	import type { StatsResponse } from '$lib/types/api';
	import PageHero from '$lib/components/PageHero.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import CodeBlock from '$lib/components/CodeBlock.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Switch } from '$lib/components/ui/switch';
	import { Badge } from '$lib/components/ui/badge';
	import { toast } from '$lib/components/ui/sonner';
	import { formatDateTimeId, formatNumberId } from '$lib/utils/format';

	let stats = $state<StatsResponse | null>(null);
	let loading = $state(true);
	let refreshing = $state(false);
	let errorMessage = $state('');
	let autoRefresh = $state(true);
	let lastUpdated = $state<Date | null>(null);

	async function fetchStats(opts: { silent?: boolean; manual?: boolean } = {}) {
		if (!opts.silent) {
			if (!stats) loading = true;
			else refreshing = true;
		}
		errorMessage = '';
		try {
			stats = await statsApi.getStats();
			lastUpdated = new Date();
			if (opts.manual) {
				toast.success('Telemetri server diperbarui.');
			}
		} catch (err) {
			const msg =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat statistik server /api/stats.';
			errorMessage = msg;
			if (opts.manual) toast.error(msg);
		} finally {
			loading = false;
			refreshing = false;
		}
	}

	onMount(() => {
		fetchStats();
	});

	// 5-second live polling with clean cleanup on unmount or pause
	$effect(() => {
		if (!autoRefresh) return;
		const intervalId = setInterval(() => {
			fetchStats({ silent: true });
		}, 5000);
		return () => clearInterval(intervalId);
	});

	const memPct = $derived.by(() => {
		if (!stats) return 0;
		const { used_bytes, total_bytes } = stats.device.memory;
		if (!total_bytes || total_bytes <= 0) return 0;
		return Math.max(0, Math.min(100, Math.round((used_bytes / total_bytes) * 100)));
	});

	const diskPct = $derived.by(() => {
		if (!stats) return 0;
		const { total_bytes, free_bytes } = stats.device.disk;
		if (!total_bytes || total_bytes <= 0) return 0;
		const usedBytes = Math.max(0, total_bytes - free_bytes);
		return Math.max(0, Math.min(100, Math.round((usedBytes / total_bytes) * 100)));
	});

	const loadPct = $derived.by(() => {
		if (!stats) return 0;
		const cores = Math.max(1, stats.device.cpu.cores || 1);
		const load1 = stats.device.cpu.load_avg?.[0] ?? 0;
		return Math.max(0, Math.min(100, Math.round((load1 / cores) * 100)));
	});

	const rawJson = $derived(stats ? JSON.stringify(stats, null, 2) : '');
</script>

<svelte:head>
	<title>Live Server Monitoring — Admin High School DxD API</title>
</svelte:head>

<div class="space-y-6">
	<PageHero
		eyebrow="Admin / Sistem"
		title="Live Server"
		accentTitle="Monitoring"
		subtitle="Pantau kondisi perangkat keras, beban CPU, memori, kapasitas disk, dan proses Rust secara real-time."
		image="/images/admin-hero-rias.png"
	>
		{#snippet badge()}
			<StatusBadge
				status={autoRefresh ? 'online' : 'pending'}
				label={autoRefresh ? 'Auto-refresh 5 detik' : 'Polling Dijeda'}
				dot={true}
			/>
		{/snippet}
		{#snippet actions()}
			<Button
				variant="outline"
				size="sm"
				onclick={() => fetchStats({ manual: true })}
				disabled={loading || refreshing}
			>
				<RefreshCw class="size-3.5 {refreshing ? 'animate-spin' : ''}" />
				Refresh
			</Button>

			<label
				class="inline-flex h-8 cursor-pointer items-center gap-2 rounded-lg border border-white/12 bg-[#16080e]/90 px-3 text-xs font-medium text-[#e2ced6]"
			>
				<Switch bind:checked={autoRefresh} aria-label="Aktifkan polling 5 detik" />
				<span>{autoRefresh ? 'Live (5d)' : 'Dijeda'}</span>
			</label>
		{/snippet}
	</PageHero>

	{#if loading && !stats}
		<LoadingState variant="page" />
	{:else if errorMessage && !stats}
		<ErrorState message={errorMessage} onRetry={() => fetchStats()} />
	{:else if stats}
		{@const d = stats.device}

		<!-- Meta Timestamp Strip -->
		<div class="dxd-card flex flex-wrap items-center justify-between gap-3 rounded-xl px-4 py-3 text-xs">
			<div class="flex flex-wrap items-center gap-2.5">
				<StatusBadge status={stats.status ? 'online' : 'offline'} dot={true} />
				<span class="font-mono font-semibold text-white">{stats.service}</span>
				<Badge variant="secondary">{d.rust}</Badge>
			</div>
			<div class="flex flex-wrap items-center gap-3 text-[#9b808b]">
				<span class="inline-flex items-center gap-1">
					<Clock class="size-3.5 text-[#ff2b5e]" />
					Server time: <strong class="font-mono text-[#e2ced6]">{formatDateTimeId(stats.time)}</strong>
				</span>
				{#if lastUpdated}
					<span class="text-[11px] text-[#7c646e]">
						Terakhir ditarik: {formatDateTimeId(lastUpdated)}
					</span>
				{/if}
			</div>
		</div>

		<!-- Detailed Live Hardware Cards -->
		<div class="grid grid-cols-1 gap-4 lg:grid-cols-2">
			<!-- Host & OS -->
			<section class="dxd-card rounded-2xl p-5 space-y-3.5">
				<div class="flex items-center gap-2.5 border-b border-[#ff2b5e]/16 pb-3">
					<div class="flex size-9 items-center justify-center rounded-xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e]">
						<Server class="size-4" />
					</div>
					<div>
						<h2 class="text-sm font-bold text-white">Host & Sistem Operasi</h2>
						<p class="text-[11px] text-[#9b808b]">Identitas mesin dan runtime layanan</p>
					</div>
				</div>

				<dl class="grid grid-cols-1 gap-2.5 text-xs sm:grid-cols-2">
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<dt class="text-[#8f727e]">Hostname</dt>
						<dd class="mt-0.5 truncate font-mono font-semibold text-white" title={d.hostname}>
							{d.hostname}
						</dd>
					</div>
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<dt class="text-[#8f727e]">Runner</dt>
						<dd class="mt-0.5 truncate font-mono font-semibold text-[#fda4af]" title={d.runner}>
							{d.runner}
						</dd>
					</div>
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<dt class="text-[#8f727e]">Platform / Arsitektur</dt>
						<dd class="mt-0.5 font-mono font-semibold text-white">{d.platform} ({d.arch})</dd>
					</div>
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<dt class="text-[#8f727e]">Versi Rust</dt>
						<dd class="mt-0.5 font-mono font-semibold text-white">{d.rust}</dd>
					</div>
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3 sm:col-span-2">
						<dt class="text-[#8f727e]">Uptime Server</dt>
						<dd class="mt-0.5 flex flex-wrap items-baseline justify-between gap-2">
							<span class="font-semibold text-emerald-400">{d.uptime}</span>
							<span class="font-mono text-[11px] text-[#8f727e]">
								({formatNumberId(d.uptime_sec)} detik)
							</span>
						</dd>
					</div>
				</dl>
			</section>

			<!-- CPU & Load Average -->
			<section class="dxd-card rounded-2xl p-5 space-y-4">
				<div class="flex items-center justify-between gap-2 border-b border-[#ff2b5e]/16 pb-3">
					<div class="flex items-center gap-2.5">
						<div class="flex size-9 items-center justify-center rounded-xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e]">
							<Cpu class="size-4" />
						</div>
						<div>
							<h2 class="text-sm font-bold text-white">CPU & Load Average</h2>
							<p class="text-[11px] text-[#9b808b]">{d.cpu.cores} core • {d.cpu.speed_mhz} MHz</p>
						</div>
					</div>
					<span class="font-mono text-lg font-extrabold text-emerald-400">{loadPct}%</span>
				</div>

				<div class="space-y-1.5">
					<p class="truncate text-xs font-medium text-[#e2ced6]" title={d.cpu.model}>
						{d.cpu.model}
					</p>
					<div class="h-2.5 w-full overflow-hidden rounded-full bg-white/10">
						<div
							class="h-full rounded-full transition-all duration-300"
							style:width="{loadPct}%"
							style:background-color={loadPct >= 85 ? '#ff2b5e' : loadPct >= 60 ? '#f59e0b' : '#22c55e'}
						></div>
					</div>
					<p class="text-[11px] text-[#8f727e]">
						Rasio beban 1 menit terhadap {d.cpu.cores} core CPU
					</p>
				</div>

				<div class="grid grid-cols-3 gap-2.5 text-center">
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-2.5">
						<p class="text-[10px] text-[#8f727e]">Load 1m</p>
						<p class="mt-0.5 font-mono text-sm font-bold text-white">
							{(d.cpu.load_avg?.[0] ?? 0).toFixed(2)}
						</p>
					</div>
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-2.5">
						<p class="text-[10px] text-[#8f727e]">Load 5m</p>
						<p class="mt-0.5 font-mono text-sm font-bold text-white">
							{(d.cpu.load_avg?.[1] ?? 0).toFixed(2)}
						</p>
					</div>
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-2.5">
						<p class="text-[10px] text-[#8f727e]">Load 15m</p>
						<p class="mt-0.5 font-mono text-sm font-bold text-white">
							{(d.cpu.load_avg?.[2] ?? 0).toFixed(2)}
						</p>
					</div>
				</div>
			</section>

			<!-- Memory & Swap -->
			<section class="dxd-card rounded-2xl p-5 space-y-4">
				<div class="flex items-center justify-between gap-2 border-b border-[#ff2b5e]/16 pb-3">
					<div class="flex items-center gap-2.5">
						<div class="flex size-9 items-center justify-center rounded-xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e]">
							<MemoryStick class="size-4" />
						</div>
						<div>
							<h2 class="text-sm font-bold text-white">Memory & Swap</h2>
							<p class="text-[11px] text-[#9b808b]">
								Terpakai {d.memory.used} dari {d.memory.total}
							</p>
						</div>
					</div>
					<span class="font-mono text-lg font-extrabold text-teal-400">{memPct}%</span>
				</div>

				<div class="space-y-1.5">
					<div class="h-2.5 w-full overflow-hidden rounded-full bg-white/10">
						<div
							class="h-full rounded-full transition-all duration-300"
							style:width="{memPct}%"
							style:background-color={memPct >= 88 ? '#ff2b5e' : '#2dd4bf'}
						></div>
					</div>
					<div class="flex flex-wrap items-center justify-between gap-2 text-[11px] text-[#9b808b]">
						<span>Tersedia: <strong class="text-white">{d.memory.available}</strong></span>
						<span class="font-mono">
							{formatNumberId(d.memory.used_bytes)} / {formatNumberId(d.memory.total_bytes)} B
						</span>
					</div>
				</div>

				<div class="grid grid-cols-1 gap-2.5 text-xs sm:grid-cols-2">
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<p class="text-[#8f727e]">Swap Terpakai / Total</p>
						<p class="mt-0.5 font-mono font-semibold text-white">
							{d.swap.used} / {d.swap.total}
						</p>
					</div>
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<p class="text-[#8f727e]">Total Swap (Bytes)</p>
						<p class="mt-0.5 font-mono font-semibold text-[#dac6ce]">
							{formatNumberId(d.swap.total_bytes)} B
						</p>
					</div>
				</div>
			</section>

			<!-- Disk Root & Rust Process -->
			<section class="dxd-card rounded-2xl p-5 space-y-4">
				<div class="flex items-center justify-between gap-2 border-b border-[#ff2b5e]/16 pb-3">
					<div class="flex items-center gap-2.5">
						<div class="flex size-9 items-center justify-center rounded-xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e]">
							<HardDrive class="size-4" />
						</div>
						<div>
							<h2 class="text-sm font-bold text-white">Disk Root & Proses Rust</h2>
							<p class="text-[11px] text-[#9b808b]">
								Terpakai {d.disk.used} • Bebas {d.disk.free} / {d.disk.total}
							</p>
						</div>
					</div>
					<span class="font-mono text-lg font-extrabold text-amber-400">{diskPct}%</span>
				</div>

				<div class="space-y-1.5">
					<div class="h-2.5 w-full overflow-hidden rounded-full bg-white/10">
						<div
							class="h-full rounded-full transition-all duration-300"
							style:width="{diskPct}%"
							style:background-color={diskPct >= 90 ? '#ff2b5e' : '#f59e0b'}
						></div>
					</div>
					<div class="flex flex-wrap items-center justify-between gap-2 text-[11px] text-[#9b808b]">
						<span>Bebas: <strong class="text-white">{formatNumberId(d.disk.free_bytes)} B</strong></span>
						<span class="font-mono">Total: {formatNumberId(d.disk.total_bytes)} B</span>
					</div>
				</div>

				<div class="grid grid-cols-1 gap-2.5 text-xs sm:grid-cols-3">
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<p class="inline-flex items-center gap-1 text-[#8f727e]">
							<Terminal class="size-3 text-[#ff2b5e]" /> PID Proses
						</p>
						<p class="mt-0.5 font-mono font-bold text-white">{d.process.pid}</p>
					</div>
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<p class="text-[#8f727e]">RSS Memory</p>
						<p class="mt-0.5 font-mono font-bold text-[#fda4af]">{d.process.rss}</p>
						<p class="font-mono text-[10px] text-[#7c646e]">
							{formatNumberId(d.process.rss_bytes)} B
						</p>
					</div>
					<div class="rounded-xl border border-white/8 bg-[#12050a]/80 p-3">
						<p class="text-[#8f727e]">Process Uptime</p>
						<p class="mt-0.5 font-semibold text-emerald-400">{d.process.uptime}</p>
					</div>
				</div>
			</section>
		</div>

		<!-- Raw Live JSON Viewer -->
		<section class="space-y-2.5">
			<div class="flex items-center gap-2">
				<Activity class="size-4 text-[#ff2b5e]" />
				<h2 class="text-sm font-bold text-white">Payload Mentah — GET /api/stats</h2>
			</div>
			<CodeBlock
				code={rawJson}
				language="json"
				title="GET /api/stats (Live JSON)"
				maxHeight="460px"
			/>
		</section>
	{/if}
</div>
