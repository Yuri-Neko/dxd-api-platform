<script lang="ts">
	import { onMount } from 'svelte';
	import { page } from '$app/state';
	import {
		ArrowRight,
		Clock,
		Code2,
		History,
		Layers,
		ListFilter,
		Lock,
		Play,
		RotateCcw,
		Terminal,
		Trash2,
		Unlock
	} from 'lucide-svelte';
	import PageHero from '$lib/components/PageHero.svelte';
	import MethodBadge from '$lib/components/MethodBadge.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import SearchInput from '$lib/components/SearchInput.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import PlaygroundRequestPanel from '$lib/components/user/PlaygroundRequestPanel.svelte';
	import PlaygroundResponsePanel from '$lib/components/user/PlaygroundResponsePanel.svelte';
	import {
		buildFinalRequestUrl,
		buildRowsFromEndpoint,
		loadPlaygroundHistory,
		makeRowId,
		savePlaygroundHistory,
		type PlaygroundHeaderRow,
		type PlaygroundHistoryItem,
		type PlaygroundParamRow,
		type PlaygroundResponseData
	} from '$lib/components/user/playgroundTypes';
	import * as Tabs from '$lib/components/ui/tabs';
	import * as Select from '$lib/components/ui/select';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import { toast } from '$lib/components/ui/sonner';
	import { ApiError, docsApi } from '$lib/api';
	import { session } from '$lib/stores/session.svelte';
	import { formatBytes, formatDateTimeId, relativeTimeId } from '$lib/utils/format';
	import type { EndpointRecord } from '$lib/types/api';

	const HTTP_METHODS = ['ALL', 'GET', 'POST', 'PUT', 'PATCH', 'DELETE'] as const;

	// Catalog state
	let loadingCatalog = $state(true);
	let catalogError = $state<string | null>(null);
	let endpoints = $state<EndpointRecord[]>([]);

	// Top sub-tabs: Request Builder | Daftar Endpoint | Riwayat
	let activeTab = $state<'builder' | 'endpoints' | 'history'>('builder');

	// Daftar Endpoint filters
	let epSearch = $state('');
	let epCategory = $state('ALL');
	let epMethod = $state<string>('ALL');

	// Request Builder state
	let selectedEndpointId = $state('');
	let reqMethod = $state('GET');
	let reqPath = $state('/api/stats');
	let reqParams = $state<PlaygroundParamRow[]>([]);
	let reqHeaders = $state<PlaygroundHeaderRow[]>([
		{
			id: makeRowId('hdr'),
			enabled: true,
			key: 'Accept',
			value: 'application/json',
			description: 'Format respons yang diharapkan'
		}
	]);
	let reqBody = $state('');

	// Live response state
	let sending = $state(false);
	let liveResponse = $state<PlaygroundResponseData | null>(null);
	let sendError = $state<string | null>(null);

	// Local history (user's own executed requests only)
	let history = $state<PlaygroundHistoryItem[]>([]);
	let clearHistoryOpen = $state(false);

	// Track applied ?endpoint= param so user edits aren't clobbered
	let appliedQueryEndpoint = $state<string | null>(null);

	const categories = $derived.by(() => {
		const set = new Set<string>();
		for (const ep of endpoints) {
			if (ep.category?.trim()) set.add(ep.category.trim());
		}
		return Array.from(set).sort((a, b) => a.localeCompare(b, 'id'));
	});

	const filteredEndpoints = $derived.by(() => {
		const q = epSearch.trim().toLowerCase();
		return endpoints.filter((ep) => {
			if (epCategory !== 'ALL' && (ep.category || 'Umum') !== epCategory) return false;
			if (epMethod !== 'ALL' && ep.method.toUpperCase() !== epMethod) return false;
			if (!q) return true;
			return (
				ep.path.toLowerCase().includes(q) ||
				ep.summary.toLowerCase().includes(q) ||
				ep.description.toLowerCase().includes(q) ||
				ep.category.toLowerCase().includes(q)
			);
		});
	});

	function applyEndpointToBuilder(ep: EndpointRecord, switchToBuilder = true) {
		selectedEndpointId = String(ep.id);
		reqMethod = ep.method.toUpperCase();
		reqPath = ep.path;
		const built = buildRowsFromEndpoint(ep);
		reqParams = built.params;
		const activeKey = session.apiKeys.find((k) => k.status === 'active');
		if (ep.auth_required && activeKey) {
			const authIdx = built.headers.findIndex(
				(h) => h.key.trim().toLowerCase() === 'authorization'
			);
			if (authIdx >= 0) {
				built.headers[authIdx] = {
					...built.headers[authIdx],
					value: `Bearer ${activeKey.key_value}`,
					enabled: true
				};
			} else {
				built.headers.push({
					id: makeRowId('hdr'),
					key: 'Authorization',
					value: `Bearer ${activeKey.key_value}`,
					enabled: true
				});
			}
		}
		reqHeaders = built.headers;
		reqBody = ep.request_body?.trim() ? ep.request_body : '';
		sendError = null;
		if (switchToBuilder) {
			activeTab = 'builder';
		}
	}

	function handleSelectEndpointById(id: string) {
		const found = endpoints.find((ep) => String(ep.id) === id);
		if (found) {
			applyEndpointToBuilder(found, false);
		}
	}

	async function loadCatalog() {
		loadingCatalog = true;
		catalogError = null;
		try {
			endpoints = await docsApi.listEndpoints();

			const queryEp = page.url.searchParams.get('endpoint');
			if (queryEp) {
				const match =
					endpoints.find((ep) => String(ep.id) === queryEp) ??
					endpoints.find((ep) => ep.path === queryEp);
				if (match) {
					appliedQueryEndpoint = queryEp;
					applyEndpointToBuilder(match, true);
					return;
				}
			}

			// Default prefill to /api/stats if present, else first endpoint
			if (!selectedEndpointId && endpoints.length > 0) {
				const statsEp =
					endpoints.find((ep) => ep.method === 'GET' && ep.path === '/api/stats') ??
					endpoints[0];
				if (statsEp) {
					applyEndpointToBuilder(statsEp, false);
				}
			}
		} catch (err) {
			catalogError =
				err instanceof ApiError
					? err.message
					: 'Gagal memuat daftar endpoint dari server Rust.';
		} finally {
			loadingCatalog = false;
		}
	}

	$effect(() => {
		const queryEp = page.url.searchParams.get('endpoint');
		if (!queryEp || queryEp === appliedQueryEndpoint || endpoints.length === 0) return;
		const match =
			endpoints.find((ep) => String(ep.id) === queryEp) ??
			endpoints.find((ep) => ep.path === queryEp);
		if (match) {
			appliedQueryEndpoint = queryEp;
			applyEndpointToBuilder(match, true);
		}
	});

	async function executeLiveRequest() {
		const { url, missingPathParams } = buildFinalRequestUrl(reqPath, reqParams);
		if (missingPathParams.length > 0) {
			toast.error(
				`Isi parameter path terlebih dahulu: ${missingPathParams.map((p) => `{${p}}`).join(', ')}`
			);
			return;
		}

		const methodUpper = reqMethod.trim().toUpperCase() || 'GET';
		const canHaveBody = methodUpper !== 'GET' && methodUpper !== 'HEAD';
		const trimmedBody = reqBody.trim();

		const fetchHeaders = new Headers();
		for (const row of reqHeaders) {
			if (!row.enabled) continue;
			const k = row.key.trim();
			if (!k) continue;
			fetchHeaders.set(k, row.value);
		}

		let requestBody: BodyInit | undefined;
		if (canHaveBody && trimmedBody) {
			if (!fetchHeaders.has('Content-Type')) {
				fetchHeaders.set('Content-Type', 'application/json');
			}
			requestBody = trimmedBody;
		}

		sending = true;
		sendError = null;
		const t0 = performance.now();

		try {
			const res = await fetch(url, {
				method: methodUpper,
				headers: fetchHeaders,
				body: requestBody,
				credentials: 'include'
			});

			const buf = await res.arrayBuffer();
			const durationMs = Math.max(1, Math.round(performance.now() - t0));
			const sizeBytes = buf.byteLength;
			const bodyText = new TextDecoder().decode(buf);
			const contentType = res.headers.get('content-type') ?? '';

			let isJson = contentType.toLowerCase().includes('json');
			if (!isJson && bodyText.trim().startsWith('{')) {
				try {
					JSON.parse(bodyText);
					isJson = true;
				} catch {
					isJson = false;
				}
			}

			const responseHeaders: Array<{ key: string; value: string }> = [];
			res.headers.forEach((value, key) => {
				responseHeaders.push({ key, value });
			});
			responseHeaders.sort((a, b) => a.key.localeCompare(b.key));

			const timestamp = new Date().toISOString();

			liveResponse = {
				status: res.status,
				statusText: res.statusText,
				durationMs,
				sizeBytes,
				contentType,
				isJson,
				bodyText,
				headers: responseHeaders,
				finalUrl: url,
				method: methodUpper,
				timestamp
			};

			// Record user's own real request to localStorage history
			const entry: PlaygroundHistoryItem = {
				id: makeRowId('hist'),
				method: methodUpper,
				path: reqPath,
				finalUrl: url,
				status: res.status,
				statusText: res.statusText,
				durationMs,
				sizeBytes,
				timestamp,
				params: reqParams.map((p) => ({ ...p })),
				headers: reqHeaders.map((h) => ({ ...h })),
				body: reqBody
			};
			history = [entry, ...history].slice(0, 30);
			savePlaygroundHistory(history);
		} catch (err) {
			const msg =
				err instanceof Error
					? err.message
					: 'Tidak dapat menghubungi endpoint. Periksa URL atau koneksi server.';
			sendError = `Gagal menjalankan fetch ke ${url}: ${msg}`;
			toast.error('Permintaan jaringan gagal dikirim.');
		} finally {
			sending = false;
		}
	}

	function loadHistoryItem(item: PlaygroundHistoryItem, runImmediately = false) {
		selectedEndpointId = '';
		reqMethod = item.method;
		reqPath = item.path;
		reqParams = item.params.map((p) => ({ ...p, id: makeRowId('param') }));
		reqHeaders = item.headers.map((h) => ({ ...h, id: makeRowId('hdr') }));
		reqBody = item.body;
		activeTab = 'builder';
		if (runImmediately) {
			executeLiveRequest();
		} else {
			toast.info(`Request ${item.method} ${item.finalUrl} dimuat ke Request Builder.`);
		}
	}

	function confirmClearHistory() {
		history = [];
		savePlaygroundHistory([]);
		clearHistoryOpen = false;
		toast.success('Riwayat Playground telah dibersihkan.');
	}

	onMount(() => {
		history = loadPlaygroundHistory();
		loadCatalog();
	});
</script>

<svelte:head>
	<title>API Playground — High School DxD Web API</title>
</svelte:head>

<div class="space-y-6">
	<!-- Breadcrumb -->
	<nav class="flex items-center gap-1.5 text-xs text-[#9b808b]" aria-label="Breadcrumb">
		<a href="/docs" class="font-semibold text-[#ff2b5e] hover:underline">Dashboard</a>
		<span>/</span>
		<span class="text-[#dac6ce]">Playground</span>
	</nav>

	<!-- Hero Banner -->
	<PageHero
		eyebrow="Interactive Tester"
		title="API"
		accentTitle="Playground"
		subtitle="Uji coba seluruh endpoint REST API secara langsung dengan respons real-time dari server Rust."
		image="/images/hero-rias-reach.png"
		imageAlt="Rias Gremory — API Playground"
	>
		{#snippet badge()}
			<Badge variant="success">Live Rust Fetch</Badge>
			{#if !loadingCatalog}
				<Badge variant="secondary">{endpoints.length} Endpoint</Badge>
			{/if}
		{/snippet}
	</PageHero>

	<!-- Main Sub-Tabs: Request Builder | Daftar Endpoint | Riwayat -->
	<Tabs.Root bind:value={activeTab} class="space-y-5">
		<div>
			<Tabs.List class="flex h-auto w-full flex-wrap justify-start gap-1 sm:w-fit">
				<Tabs.Trigger value="builder" class="px-2.5 text-xs sm:px-3 sm:text-sm">
					<Terminal class="size-3.5" />
					<span>Request Builder</span>
				</Tabs.Trigger>
				<Tabs.Trigger value="endpoints" class="px-2.5 text-xs sm:px-3 sm:text-sm">
					<ListFilter class="size-3.5" />
					<span>Daftar Endpoint</span>
					{#if endpoints.length > 0}
						<span class="rounded-full bg-white/15 px-1.5 py-0.2 text-[10px]">
							{endpoints.length}
						</span>
					{/if}
				</Tabs.Trigger>
				<Tabs.Trigger value="history" class="px-2.5 text-xs sm:px-3 sm:text-sm">
					<History class="size-3.5" />
					<span>Riwayat</span>
					<span class="rounded-full bg-white/15 px-1.5 py-0.2 text-[10px]">
						{history.length}
					</span>
				</Tabs.Trigger>
			</Tabs.List>
		</div>

		<!-- SUB-TAB 1: REQUEST BUILDER -->
		<Tabs.Content value="builder">
			{#if catalogError && endpoints.length === 0}
				<div class="mb-4">
					<ErrorState
						title="Gagal Memuat Katalog Endpoint"
						message={catalogError}
						onRetry={loadCatalog}
					/>
				</div>
			{/if}

			<div class="grid grid-cols-1 gap-5 xl:grid-cols-2">
				<PlaygroundRequestPanel
					{endpoints}
					apiKeys={session.apiKeys}
					bind:selectedEndpointId
					bind:method={reqMethod}
					bind:path={reqPath}
					bind:params={reqParams}
					bind:headers={reqHeaders}
					bind:body={reqBody}
					{sending}
					onSelectEndpoint={handleSelectEndpointById}
					onSend={executeLiveRequest}
				/>

				<PlaygroundResponsePanel
					response={liveResponse}
					loading={sending}
					error={sendError}
					onRetry={executeLiveRequest}
				/>
			</div>
		</Tabs.Content>

		<!-- SUB-TAB 2: DAFTAR ENDPOINT -->
		<Tabs.Content value="endpoints" class="space-y-4">
			<!-- Filter Toolbar matching mockup -->
			<div class="dxd-card flex flex-col gap-3 rounded-2xl p-4 lg:flex-row lg:items-center">
				<div class="w-full shrink-0 lg:w-52">
					<Select.NativeSelect
						bind:value={epCategory}
						aria-label="Filter kategori endpoint"
					>
						<option value="ALL">Semua Kategori ({endpoints.length})</option>
						{#each categories as cat (cat)}
							<option value={cat}>{cat}</option>
						{/each}
					</Select.NativeSelect>
				</div>

				<!-- Method Filter Pills -->
				<div class="flex flex-wrap items-center gap-1.5">
					{#each HTTP_METHODS as m (m)}
						{@const active = epMethod === m}
						<button
							type="button"
							onclick={() => (epMethod = m)}
							class="cursor-pointer rounded-lg border px-3 py-1.5 font-mono text-xs font-bold transition-all {active
								? 'dxd-btn-crimson border-[#ff2b5e]'
								: 'border-white/12 bg-[#16080e] text-[#c8b2bb] hover:border-[#ff2b5e]/45 hover:text-white'}"
						>
							{m === 'ALL' ? 'Semua' : m}
						</button>
					{/each}
				</div>

				<div class="w-full min-w-0 flex-1 lg:max-w-xs lg:ml-auto">
					<SearchInput bind:value={epSearch} placeholder="Cari endpoint..." />
				</div>
			</div>

			{#if loadingCatalog}
				<LoadingState variant="table" count={6} />
			{:else if catalogError}
				<ErrorState
					title="Gagal Memuat Endpoint"
					message={catalogError}
					onRetry={loadCatalog}
				/>
			{:else if filteredEndpoints.length === 0}
				<EmptyState
					icon={Code2}
					title="Endpoint Tidak Ditemukan"
					description="Tidak ada endpoint yang cocok dengan kombinasi filter atau pencarian Anda."
				>
					{#snippet action()}
						<Button
							variant="outline"
							size="sm"
							onclick={() => {
								epSearch = '';
								epCategory = 'ALL';
								epMethod = 'ALL';
							}}
						>
							<RotateCcw class="size-3.5" />
							<span>Reset Filter</span>
						</Button>
					{/snippet}
				</EmptyState>
			{:else}
				<div class="space-y-2.5">
					{#each filteredEndpoints as ep (ep.id)}
						<div
							class="dxd-card dxd-card-interactive flex flex-col gap-3 rounded-xl p-4 lg:flex-row lg:items-center lg:justify-between"
						>
							<div class="flex min-w-0 flex-1 items-start gap-3">
								<div
									class="mt-0.5 hidden size-9 shrink-0 items-center justify-center rounded-lg border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e] sm:flex"
								>
									<Layers class="size-4" />
								</div>
								<div class="min-w-0 flex-1 space-y-1">
									<div class="flex flex-wrap items-center gap-2">
										<h3 class="text-sm font-bold text-white">{ep.summary}</h3>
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
									{#if ep.description}
										<p class="line-clamp-1 text-xs text-[#9b808b]">{ep.description}</p>
									{/if}
								</div>
							</div>

							<div class="flex flex-wrap items-center gap-2.5 lg:shrink-0">
								<MethodBadge method={ep.method} />
								<code
									class="max-w-full break-all rounded-md border border-white/10 bg-[#0d0408] px-2.5 py-1 font-mono text-xs text-[#f3e4ea] lg:max-w-[260px] lg:truncate"
								>
									{ep.path}
								</code>
								<Badge variant="outline">{ep.category}</Badge>
								<Button size="sm" onclick={() => applyEndpointToBuilder(ep, true)}>
									<span>Coba</span>
									<ArrowRight class="size-3.5" />
								</Button>
							</div>
						</div>
					{/each}
				</div>
			{/if}
		</Tabs.Content>

		<!-- SUB-TAB 3: RIWAYAT -->
		<Tabs.Content value="history" class="space-y-4">
			<div class="flex flex-wrap items-center justify-between gap-2">
				<div>
					<h2 class="text-base font-bold text-white">Riwayat Request Browser Ini</h2>
					<p class="text-xs text-[#9b808b]">
						Menyimpan hingga 30 permintaan nyata terakhir yang Anda jalankan di Playground (tersimpan lokal di browser).
					</p>
				</div>
				{#if history.length > 0}
					<Button
						variant="destructive"
						size="sm"
						onclick={() => (clearHistoryOpen = true)}
					>
						<Trash2 class="size-3.5" />
						<span>Bersihkan Riwayat</span>
					</Button>
				{/if}
			</div>

			{#if history.length === 0}
				<EmptyState
					icon={History}
					title="Belum Ada Riwayat Request"
					description="Riwayat akan terisi otomatis setelah Anda menjalankan permintaan nyata di tab Request Builder."
				>
					{#snippet action()}
						<Button size="sm" onclick={() => (activeTab = 'builder')}>
							<Terminal class="size-3.5" />
							<span>Buka Request Builder</span>
						</Button>
					{/snippet}
				</EmptyState>
			{:else}
				<div class="space-y-2.5">
					{#each history as item (item.id)}
						<div
							class="dxd-card flex flex-col gap-3 rounded-xl p-4 sm:flex-row sm:items-center sm:justify-between"
						>
							<div class="min-w-0 flex-1 space-y-1.5">
								<div class="flex flex-wrap items-center gap-2">
									<MethodBadge method={item.method} size="sm" />
									<code class="break-all font-mono text-xs font-semibold text-white">
										{item.finalUrl}
									</code>
								</div>
								<div class="flex flex-wrap items-center gap-2.5 text-[11px] text-[#9b808b]">
									<StatusBadge
										status={item.status}
										label={`${item.status}${item.statusText ? ` ${item.statusText}` : ''}`}
									/>
									<span class="inline-flex items-center gap-1 font-mono text-[#dac6ce]">
										<Clock class="size-3 text-[#ff2b5e]" />
										{item.durationMs} ms
									</span>
									<span class="font-mono">{formatBytes(item.sizeBytes)}</span>
									<span title={formatDateTimeId(item.timestamp)}>
										{relativeTimeId(item.timestamp)}
									</span>
								</div>
							</div>

							<div class="flex shrink-0 flex-wrap items-center gap-2">
								<Button
									variant="outline"
									size="sm"
									onclick={() => loadHistoryItem(item, false)}
								>
									<span>Muat</span>
								</Button>
								<Button
									size="sm"
									onclick={() => loadHistoryItem(item, true)}
									disabled={sending}
								>
									<Play class="size-3.5" />
									<span>Muat Ulang</span>
								</Button>
							</div>
						</div>
					{/each}
				</div>
			{/if}
		</Tabs.Content>
	</Tabs.Root>

	<ConfirmDialog
		bind:open={clearHistoryOpen}
		title="Bersihkan Semua Riwayat?"
		description="Seluruh riwayat request Playground yang tersimpan di browser ini akan dihapus."
		confirmLabel="Ya, Bersihkan"
		destructive
		onConfirm={confirmClearHistory}
	/>
</div>
