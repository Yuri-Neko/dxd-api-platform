<script lang="ts">
	import { page } from '$app/state';
	import {
		ArrowLeft,
		ArrowRight,
		Braces,
		Check,
		Clock,
		Code2,
		Copy,
		FileJson,
		ListFilter,
		Lock,
		SlidersHorizontal,
		Terminal,
		Unlock
	} from 'lucide-svelte';
	import PublicLayout from '$lib/layouts/PublicLayout.svelte';
	import PageHero from '$lib/components/PageHero.svelte';
	import MethodBadge from '$lib/components/MethodBadge.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import CodeBlock from '$lib/components/CodeBlock.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import * as Card from '$lib/components/ui/card';
	import * as Tabs from '$lib/components/ui/tabs';
	import * as Table from '$lib/components/ui/table';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import { toast } from '$lib/components/ui/sonner';
	import { ApiError, docsApi } from '$lib/api';
	import { formatDateTimeId, formatJsonSafe } from '$lib/utils/format';
	import type { EndpointRecord } from '$lib/types/api';

	const endpointId = $derived(page.params.id ?? '');

	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let notFound = $state(false);
	let endpoint = $state<EndpointRecord | null>(null);
	let exampleTab = $state<'curl' | 'fetch'>('curl');
	let copiedPath = $state(false);

	const originUrl = $derived(
		typeof window !== 'undefined' ? window.location.origin : 'http://127.0.0.1:19133'
	);

	const sampleUrl = $derived.by(() => {
		if (!endpoint) return '';
		let builtPath = endpoint.path;
		const queryParams: string[] = [];

		for (const p of endpoint.request_params ?? []) {
			if (p.in === 'path') {
				builtPath = builtPath.replaceAll(`{${p.name}}`, `<${p.name}>`);
			} else if (p.in === 'query') {
				queryParams.push(`${encodeURIComponent(p.name)}=<${p.name}>`);
			}
		}

		const qs = queryParams.length > 0 ? `?${queryParams.join('&')}` : '';
		return `${originUrl}${builtPath}${qs}`;
	});

	const generatedCurl = $derived.by(() => {
		if (!endpoint) return '';
		const lines: string[] = [`curl -X ${endpoint.method} "${sampleUrl}"`];
		const seenHeaders = new Set<string>();

		for (const h of endpoint.request_headers ?? []) {
			const lower = h.name.toLowerCase();
			seenHeaders.add(lower);
			const val =
				lower === 'authorization'
					? 'Bearer <YOUR_API_KEY>'
					: lower === 'content-type'
						? 'application/json'
						: `<${h.name}>`;
			lines.push(`  -H "${h.name}: ${val}"`);
		}

		if (endpoint.auth_required && !seenHeaders.has('authorization')) {
			lines.push(`  -H "Authorization: Bearer <YOUR_API_KEY>"`);
		}
		if (!seenHeaders.has('accept')) {
			lines.push(`  -H "Accept: application/json"`);
		}

		const hasBody =
			endpoint.request_body.trim() !== '' &&
			endpoint.method !== 'GET' &&
			endpoint.method !== 'HEAD';

		if (hasBody) {
			if (!seenHeaders.has('content-type')) {
				lines.push(`  -H "Content-Type: application/json"`);
			}
			const cleanBody = formatJsonSafe(endpoint.request_body).replace(/'/g, "'\\''");
			lines.push(`  -d '${cleanBody}'`);
		}

		return lines.join(' \\\n');
	});

	const generatedFetch = $derived.by(() => {
		if (!endpoint) return '';
		const headerEntries: Record<string, string> = {};

		for (const h of endpoint.request_headers ?? []) {
			const lower = h.name.toLowerCase();
			headerEntries[h.name] =
				lower === 'authorization'
					? 'Bearer <YOUR_API_KEY>'
					: lower === 'content-type'
						? 'application/json'
						: `<${h.name}>`;
		}

		const hasAuthHeader = Object.keys(headerEntries).some(
			(k) => k.toLowerCase() === 'authorization'
		);
		if (endpoint.auth_required && !hasAuthHeader) {
			headerEntries['Authorization'] = 'Bearer <YOUR_API_KEY>';
		}
		const hasAccept = Object.keys(headerEntries).some((k) => k.toLowerCase() === 'accept');
		if (!hasAccept) {
			headerEntries['Accept'] = 'application/json';
		}

		const hasBody =
			endpoint.request_body.trim() !== '' &&
			endpoint.method !== 'GET' &&
			endpoint.method !== 'HEAD';

		if (hasBody) {
			const hasCt = Object.keys(headerEntries).some(
				(k) => k.toLowerCase() === 'content-type'
			);
			if (!hasCt) {
				headerEntries['Content-Type'] = 'application/json';
			}
		}

		const headersJson = JSON.stringify(headerEntries, null, 2)
			.split('\n')
			.map((l, i) => (i === 0 ? l : `  ${l}`))
			.join('\n');

		const bodySnippet = hasBody
			? `,\n  body: JSON.stringify(${formatJsonSafe(endpoint.request_body)
					.split('\n')
					.map((l, i) => (i === 0 ? l : `  ${l}`))
					.join('\n')})`
			: '';

		return `const res = await fetch('${sampleUrl}', {\n  method: '${endpoint.method}',\n  credentials: 'include',\n  headers: ${headersJson}${bodySnippet}\n});\n\nconst data = await res.json();\nconsole.log(res.status, data);`;
	});

	async function loadEndpointDetail(id: string) {
		if (!id) {
			notFound = true;
			loadError = 'ID endpoint tidak valid.';
			loading = false;
			return;
		}
		loading = true;
		loadError = null;
		notFound = false;
		try {
			endpoint = await docsApi.getEndpoint(id);
		} catch (err) {
			endpoint = null;
			if (err instanceof ApiError) {
				notFound = err.status === 404;
				loadError = err.message;
			} else {
				loadError = 'Gagal memuat detail endpoint dari server.';
			}
		} finally {
			loading = false;
		}
	}

	async function copyPath() {
		if (!endpoint) return;
		try {
			await navigator.clipboard.writeText(endpoint.path);
			copiedPath = true;
			toast.success(`Path ${endpoint.path} berhasil disalin.`);
			setTimeout(() => {
				copiedPath = false;
			}, 1600);
		} catch {
			toast.error('Gagal menyalin path.');
		}
	}

	$effect(() => {
		const id = endpointId;
		loadEndpointDetail(id);
	});
</script>

<svelte:head>
	<title>
		{endpoint ? `${endpoint.method} ${endpoint.path}` : `Detail Endpoint #${endpointId}`} — High School DxD Web API
	</title>
</svelte:head>

<PublicLayout>
	<div class="mx-auto max-w-6xl space-y-6 px-4 py-6 sm:px-6 lg:px-8">
		<!-- Breadcrumb -->
		<nav
			class="flex flex-wrap items-center gap-1.5 text-xs text-[#9b808b]"
			aria-label="Breadcrumb"
		>
			<a href="/" class="font-semibold text-[#ff2b5e] hover:underline">Beranda</a>
			<span>/</span>
			<a href="/endpoints" class="font-semibold text-[#ff2b5e] hover:underline">Endpoint</a>
			{#if endpoint}
				<span>/</span>
				<span class="text-[#dac6ce]">{endpoint.category}</span>
				<span>/</span>
				<span class="break-all font-mono text-white">{endpoint.path}</span>
			{:else}
				<span>/</span>
				<span class="font-mono text-[#dac6ce]">#{endpointId}</span>
			{/if}
		</nav>

		{#if loading}
			<LoadingState variant="page" />
		{:else if loadError || !endpoint}
			<div class="space-y-4">
				<ErrorState
					title={notFound ? 'Endpoint Tidak Ditemukan (404)' : 'Gagal Memuat Detail Endpoint'}
					message={loadError ?? 'Endpoint yang Anda cari tidak tersedia di katalog.'}
					onRetry={notFound ? undefined : () => loadEndpointDetail(endpointId)}
				/>
				<div class="flex justify-center">
					<Button href="/endpoints" variant="outline">
						<ArrowLeft class="size-4" />
						<span>Kembali ke Daftar Endpoint</span>
					</Button>
				</div>
			</div>
		{:else}
			{@const ep = endpoint}
			<!-- Endpoint Hero Banner -->
			<PageHero
				eyebrow={ep.category}
				title={ep.summary}
				subtitle={ep.description || 'Dokumentasi resmi spesifikasi request dan respons endpoint.'}
				image="/images/hero-rias-reach.png"
				imageAlt={`Dokumentasi ${ep.method} ${ep.path}`}
			>
				{#snippet badge()}
					<MethodBadge method={ep.method} size="sm" />
					<StatusBadge status={ep.status} dot />
					{#if ep.auth_required}
						<Badge variant="warning">
							<Lock class="size-3" />
							Wajib Autentikasi
						</Badge>
					{:else}
						<Badge variant="secondary">
							<Unlock class="size-3" />
							Akses Publik
						</Badge>
					{/if}
				{/snippet}
				{#snippet actions()}
					<Button href={`/playground?endpoint=${ep.id}`}>
						<Terminal class="size-4" />
						<span>Coba di Playground</span>
						<ArrowRight class="size-4" />
					</Button>
					<Button variant="outline" onclick={copyPath}>
						{#if copiedPath}
							<Check class="size-4 text-emerald-400" />
							<span>Path Tersalin</span>
						{:else}
							<Copy class="size-4" />
							<span>Salin Path</span>
						{/if}
					</Button>
					<Button href="/endpoints" variant="secondary">
						<ArrowLeft class="size-4" />
						<span>Semua Endpoint</span>
					</Button>
				{/snippet}
			</PageHero>

			<!-- Method & Path Banner Strip -->
			<div
				class="dxd-card flex flex-col gap-3 rounded-2xl p-4 sm:flex-row sm:items-center sm:justify-between"
			>
				<div class="flex min-w-0 flex-wrap items-center gap-2.5">
					<MethodBadge method={endpoint.method} size="md" />
					<code class="break-all font-mono text-sm font-bold text-white sm:text-base">
						{endpoint.path}
					</code>
				</div>
				<div class="flex shrink-0 items-center gap-2 text-xs text-[#9b808b]">
					<Clock class="size-3.5 text-[#ff2b5e]" />
					<span>Diperbarui {formatDateTimeId(endpoint.updated_at)}</span>
				</div>
			</div>

			<!-- Full Description & Metadata -->
			<Card.Root>
				<Card.Header class="border-b border-[#ff2b5e]/16 pb-3.5">
					<Card.Title class="flex items-center gap-2 text-base">
						<Code2 class="size-4 text-[#ff2b5e]" />
						<span>Ringkasan &amp; Spesifikasi</span>
					</Card.Title>
				</Card.Header>
				<Card.Content class="space-y-4 pt-4">
					<p class="text-sm leading-relaxed text-[#e2ced6]">
						{endpoint.description || endpoint.summary}
					</p>
					<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-4">
						<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3">
							<p class="text-[11px] text-[#9b808b]">Metode HTTP</p>
							<div class="mt-1.5">
								<MethodBadge method={endpoint.method} />
							</div>
						</div>
						<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3">
							<p class="text-[11px] text-[#9b808b]">Kategori</p>
							<p class="mt-1.5 text-sm font-bold text-white">{endpoint.category}</p>
						</div>
						<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3">
							<p class="text-[11px] text-[#9b808b]">Status</p>
							<div class="mt-1.5">
								<StatusBadge status={endpoint.status} dot />
							</div>
						</div>
						<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3">
							<p class="text-[11px] text-[#9b808b]">Autentikasi</p>
							<p class="mt-1.5 text-sm font-bold text-white">
								{endpoint.auth_required ? 'Cookie Sesi / API Key' : 'Publik (Opsional)'}
							</p>
						</div>
					</div>
				</Card.Content>
			</Card.Root>

			<!-- Request Parameters -->
			<Card.Root>
				<Card.Header class="border-b border-[#ff2b5e]/16 pb-3.5">
					<div class="flex items-center justify-between gap-2">
						<Card.Title class="flex items-center gap-2 text-base">
							<SlidersHorizontal class="size-4 text-[#ff2b5e]" />
							<span>Request Parameters</span>
						</Card.Title>
						<Badge variant="secondary">{endpoint.request_params.length} parameter</Badge>
					</div>
				</Card.Header>
				<Card.Content class="pt-4">
					{#if endpoint.request_params.length === 0}
						<p class="rounded-xl border border-dashed border-[#ff2b5e]/20 bg-[#0d0408]/60 p-4 text-xs text-[#9b808b]">
							Endpoint ini tidak memerlukan parameter <code class="font-mono text-[#fda4af]">path</code> maupun <code class="font-mono text-[#fda4af]">query</code>.
						</p>
					{:else}
						<!-- Mobile Stacked Cards (< sm) -->
						<div class="space-y-2.5 sm:hidden">
							{#each endpoint.request_params as param (param.name + param.in)}
								<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3 space-y-1.5">
									<div class="flex flex-wrap items-center justify-between gap-2">
										<code class="font-mono text-xs font-bold text-white">{param.name}</code>
										<div class="flex items-center gap-1.5">
											<Badge variant="outline" class="font-mono text-[10px]">{param.in}</Badge>
											<Badge variant={param.required ? 'destructive' : 'secondary'} class="text-[10px]">
												{param.required ? 'Wajib' : 'Opsional'}
											</Badge>
										</div>
									</div>
									<p class="font-mono text-[11px] text-[#fda4af]">Tipe: {param.type}</p>
									{#if param.description}
										<p class="text-xs text-[#b99fa9]">{param.description}</p>
									{/if}
								</div>
							{/each}
						</div>

						<!-- Desktop Table (>= sm) -->
						<div class="hidden overflow-hidden rounded-xl border border-[#ff2b5e]/20 bg-[#0f0509] sm:block">
							<Table.Root>
								<Table.Header>
									<Table.Row>
										<Table.Head>Nama</Table.Head>
										<Table.Head>Lokasi</Table.Head>
										<Table.Head>Tipe</Table.Head>
										<Table.Head>Sifat</Table.Head>
										<Table.Head>Deskripsi</Table.Head>
									</Table.Row>
								</Table.Header>
								<Table.Body>
									{#each endpoint.request_params as param (param.name + param.in)}
										<Table.Row>
											<Table.Cell class="font-mono text-xs font-bold text-white">
												{param.name}
											</Table.Cell>
											<Table.Cell>
												<Badge variant="outline" class="font-mono text-[10px] uppercase">
													{param.in}
												</Badge>
											</Table.Cell>
											<Table.Cell class="font-mono text-xs text-[#fda4af]">
												{param.type}
											</Table.Cell>
											<Table.Cell>
												<Badge variant={param.required ? 'destructive' : 'secondary'}>
													{param.required ? 'Wajib' : 'Opsional'}
												</Badge>
											</Table.Cell>
											<Table.Cell class="text-xs text-[#dac6ce]">
												{param.description || '—'}
											</Table.Cell>
										</Table.Row>
									{/each}
								</Table.Body>
							</Table.Root>
						</div>
					{/if}
				</Card.Content>
			</Card.Root>

			<!-- Request Headers -->
			<Card.Root>
				<Card.Header class="border-b border-[#ff2b5e]/16 pb-3.5">
					<div class="flex items-center justify-between gap-2">
						<Card.Title class="flex items-center gap-2 text-base">
							<ListFilter class="size-4 text-[#ff2b5e]" />
							<span>Request Headers</span>
						</Card.Title>
						<Badge variant="secondary">{endpoint.request_headers.length} header</Badge>
					</div>
				</Card.Header>
				<Card.Content class="space-y-3 pt-4">
					{#if endpoint.request_headers.length === 0}
						<p class="rounded-xl border border-dashed border-[#ff2b5e]/20 bg-[#0d0408]/60 p-4 text-xs text-[#9b808b]">
							Tidak ada header khusus yang diwajibkan untuk endpoint ini.
							{#if endpoint.auth_required}
								Sertakan cookie sesi <code class="font-mono text-[#fda4af]">dxd_session</code> atau header <code class="font-mono text-[#fda4af]">Authorization: Bearer &lt;API_KEY&gt;</code>.
							{/if}
						</p>
					{:else}
						<div class="space-y-2.5 sm:hidden">
							{#each endpoint.request_headers as hdr (hdr.name)}
								<div class="rounded-xl border border-white/10 bg-[#11050a]/90 p-3 space-y-1.5">
									<div class="flex flex-wrap items-center justify-between gap-2">
										<code class="font-mono text-xs font-bold text-white">{hdr.name}</code>
										<Badge variant={hdr.required ? 'destructive' : 'secondary'} class="text-[10px]">
											{hdr.required ? 'Wajib' : 'Opsional'}
										</Badge>
									</div>
									<p class="font-mono text-[11px] text-[#fda4af]">Tipe: {hdr.type}</p>
									{#if hdr.description}
										<p class="text-xs text-[#b99fa9]">{hdr.description}</p>
									{/if}
								</div>
							{/each}
						</div>

						<div class="hidden overflow-hidden rounded-xl border border-[#ff2b5e]/20 bg-[#0f0509] sm:block">
							<Table.Root>
								<Table.Header>
									<Table.Row>
										<Table.Head>Nama Header</Table.Head>
										<Table.Head>Tipe</Table.Head>
										<Table.Head>Sifat</Table.Head>
										<Table.Head>Deskripsi</Table.Head>
									</Table.Row>
								</Table.Header>
								<Table.Body>
									{#each endpoint.request_headers as hdr (hdr.name)}
										<Table.Row>
											<Table.Cell class="font-mono text-xs font-bold text-white">
												{hdr.name}
											</Table.Cell>
											<Table.Cell class="font-mono text-xs text-[#fda4af]">
												{hdr.type}
											</Table.Cell>
											<Table.Cell>
												<Badge variant={hdr.required ? 'destructive' : 'secondary'}>
													{hdr.required ? 'Wajib' : 'Opsional'}
												</Badge>
											</Table.Cell>
											<Table.Cell class="text-xs text-[#dac6ce]">
												{hdr.description || '—'}
											</Table.Cell>
										</Table.Row>
									{/each}
								</Table.Body>
							</Table.Root>
						</div>
					{/if}
				</Card.Content>
			</Card.Root>

			<!-- Request Body (if non-empty) -->
			{#if endpoint.request_body.trim()}
				<Card.Root>
					<Card.Header class="border-b border-[#ff2b5e]/16 pb-3.5">
						<Card.Title class="flex items-center gap-2 text-base">
							<Braces class="size-4 text-[#ff2b5e]" />
							<span>Request Body (JSON)</span>
						</Card.Title>
						<Card.Description>
							Struktur contoh payload JSON yang diterima oleh endpoint ini.
						</Card.Description>
					</Card.Header>
					<Card.Content class="pt-4">
						<CodeBlock
							code={endpoint.request_body}
							language="json"
							title="Request Payload (application/json)"
							prettyJson
						/>
					</Card.Content>
				</Card.Root>
			{/if}

			<!-- Dynamic Request Examples & Sample Response -->
			<div class="grid grid-cols-1 gap-5 lg:grid-cols-2">
				<!-- Generated Examples: cURL & JS Fetch -->
				<Card.Root class="min-w-0">
					<Card.Header class="border-b border-[#ff2b5e]/16 pb-3.5">
						<Card.Title class="flex items-center gap-2 text-base">
							<Terminal class="size-4 text-[#ff2b5e]" />
							<span>Contoh Request</span>
						</Card.Title>
						<Card.Description>
							Dibangkitkan otomatis dari metode, path, header, dan payload endpoint ini.
						</Card.Description>
					</Card.Header>
					<Card.Content class="pt-4">
						<Tabs.Root bind:value={exampleTab}>
							<Tabs.List>
								<Tabs.Trigger value="curl">cURL</Tabs.Trigger>
								<Tabs.Trigger value="fetch">JavaScript Fetch</Tabs.Trigger>
							</Tabs.List>
							<Tabs.Content value="curl" class="pt-2">
								<CodeBlock code={generatedCurl} language="bash" title="cURL" maxHeight="380px" />
							</Tabs.Content>
							<Tabs.Content value="fetch" class="pt-2">
								<CodeBlock
									code={generatedFetch}
									language="javascript"
									title="JavaScript (Fetch API)"
									maxHeight="380px"
								/>
							</Tabs.Content>
						</Tabs.Root>
					</Card.Content>
				</Card.Root>

				<!-- Sample Response -->
				<Card.Root class="min-w-0">
					<Card.Header class="border-b border-[#ff2b5e]/16 pb-3.5">
						<Card.Title class="flex items-center gap-2 text-base">
							<FileJson class="size-4 text-[#ff2b5e]" />
							<span>Contoh Response</span>
						</Card.Title>
						<Card.Description>
							Format respons resmi yang dikembalikan oleh server Rust.
						</Card.Description>
					</Card.Header>
					<Card.Content class="pt-4">
						{#if endpoint.sample_response.trim()}
							<CodeBlock
								code={endpoint.sample_response}
								language="json"
								title="Sample Response (JSON)"
								prettyJson
								maxHeight="380px"
							/>
						{:else}
							<div
								class="rounded-xl border border-dashed border-[#ff2b5e]/20 bg-[#0d0408]/60 p-6 text-center text-xs text-[#9b808b]"
							>
								Contoh respons belum diisi untuk endpoint ini. Uji langsung di Playground untuk melihat respons aslinya.
							</div>
						{/if}
					</Card.Content>
				</Card.Root>
			</div>
		{/if}
	</div>
</PublicLayout>
