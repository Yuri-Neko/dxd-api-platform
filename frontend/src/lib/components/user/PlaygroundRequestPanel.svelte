<script lang="ts">
	import {
		AlertTriangle,
		Braces,
		CheckCircle2,
		Eraser,
		KeyRound,
		Loader2,
		Plus,
		Send,
		Sparkles,
		Trash2
	} from 'lucide-svelte';
	import * as Card from '$lib/components/ui/card';
	import * as Tabs from '$lib/components/ui/tabs';
	import * as Select from '$lib/components/ui/select';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Textarea } from '$lib/components/ui/textarea';
	import { Badge } from '$lib/components/ui/badge';
	import MethodBadge from '$lib/components/MethodBadge.svelte';
	import { toast } from '$lib/components/ui/sonner';
	import type { ApiKeyRecord, EndpointRecord } from '$lib/types/api';
	import {
		buildFinalRequestUrl,
		makeRowId,
		type PlaygroundHeaderRow,
		type PlaygroundParamRow
	} from './playgroundTypes';

	interface Props {
		endpoints: EndpointRecord[];
		apiKeys: ApiKeyRecord[];
		selectedEndpointId: string;
		method: string;
		path: string;
		params: PlaygroundParamRow[];
		headers: PlaygroundHeaderRow[];
		body: string;
		sending: boolean;
		onSelectEndpoint: (id: string) => void;
		onSend: () => void | Promise<void>;
	}

	let {
		endpoints,
		apiKeys,
		selectedEndpointId = $bindable(''),
		method = $bindable('GET'),
		path = $bindable('/api/stats'),
		params = $bindable([]),
		headers = $bindable([]),
		body = $bindable(''),
		sending = false,
		onSelectEndpoint,
		onSend
	}: Props = $props();

	const METHODS = ['GET', 'POST', 'PUT', 'PATCH', 'DELETE'] as const;

	let configTab = $state<'params' | 'headers' | 'body'>('params');
	let chosenApiKeyId = $state<string>('');

	const activeApiKeys = $derived(
		apiKeys.filter((k) => k.status?.toLowerCase() === 'active' || !k.status)
	);

	$effect(() => {
		if (!chosenApiKeyId && activeApiKeys.length > 0) {
			chosenApiKeyId = String(activeApiKeys[0].id);
		}
	});

	const resolvedPreview = $derived(buildFinalRequestUrl(path, params));

	const selectedEndpoint = $derived(
		endpoints.find((ep) => String(ep.id) === selectedEndpointId) ?? null
	);

	const jsonValidation = $derived.by(() => {
		const trimmed = body.trim();
		if (!trimmed) return { valid: true, error: null as string | null };
		try {
			JSON.parse(trimmed);
			return { valid: true, error: null as string | null };
		} catch (err) {
			return {
				valid: false,
				error: err instanceof Error ? err.message : 'Format JSON tidak valid.'
			};
		}
	});

	const enabledParamsCount = $derived(
		params.filter((p) => p.enabled && p.key.trim() !== '').length
	);
	const enabledHeadersCount = $derived(
		headers.filter((h) => h.enabled && h.key.trim() !== '').length
	);

	function handleEndpointChange(e: Event) {
		const val = (e.currentTarget as HTMLSelectElement).value;
		selectedEndpointId = val;
		if (val) {
			onSelectEndpoint(val);
		}
	}

	function addParamRow(location: 'query' | 'path' = 'query') {
		params = [
			...params,
			{
				id: makeRowId('param'),
				enabled: true,
				key: '',
				value: '',
				location
			}
		];
	}

	function removeParamRow(id: string) {
		params = params.filter((p) => p.id !== id);
	}

	function addHeaderRow() {
		headers = [
			...headers,
			{
				id: makeRowId('hdr'),
				enabled: true,
				key: '',
				value: ''
			}
		];
	}

	function removeHeaderRow(id: string) {
		headers = headers.filter((h) => h.id !== id);
	}

	function injectSelectedApiKey() {
		const found = activeApiKeys.find((k) => String(k.id) === chosenApiKeyId) ?? activeApiKeys[0];
		if (!found) {
			toast.error('Anda belum memiliki API Key aktif. Buat terlebih dahulu di halaman Profil.');
			return;
		}
		const existingIdx = headers.findIndex((h) => h.key.trim().toLowerCase() === 'authorization');
		if (existingIdx >= 0) {
			headers = headers.map((h, i) =>
				i === existingIdx
					? { ...h, enabled: true, key: 'Authorization', value: `Bearer ${found.key_value}` }
					: h
			);
		} else {
			headers = [
				...headers,
				{
					id: makeRowId('hdr'),
					enabled: true,
					key: 'Authorization',
					value: `Bearer ${found.key_value}`,
					description: `API Key: ${found.name}`
				}
			];
		}
		configTab = 'headers';
		toast.success(`API Key "${found.name}" disisipkan ke header Authorization.`);
	}

	function formatBodyJson() {
		const trimmed = body.trim();
		if (!trimmed) {
			toast.info('Body JSON masih kosong.');
			return;
		}
		try {
			body = JSON.stringify(JSON.parse(trimmed), null, 2);
			toast.success('JSON berhasil dirapikan.');
		} catch {
			toast.error('Tidak dapat merapikan JSON: periksa sintaks Anda.');
		}
	}

	function handleFormSubmit(e: SubmitEvent) {
		e.preventDefault();
		onSend();
	}
</script>

<Card.Root class="flex min-w-0 flex-col">
	<Card.Header class="border-b border-[#ff2b5e]/16 pb-4">
		<div class="flex flex-wrap items-center justify-between gap-2">
			<div>
				<Card.Title class="flex items-center gap-2 text-base">
					<Send class="size-4 text-[#ff2b5e]" />
					<span>Request Builder</span>
				</Card.Title>
				<Card.Description>
					Pilih endpoint dari katalog nyata atau masukkan path API secara manual.
				</Card.Description>
			</div>
			{#if selectedEndpoint}
				<Badge variant="outline" class="max-w-full truncate">
					{selectedEndpoint.category}
				</Badge>
			{/if}
		</div>
	</Card.Header>

	<Card.Content class="space-y-4 pt-5">
		<!-- Quick Endpoint Selector -->
		<div class="space-y-1.5">
			<label for="pg-endpoint-select" class="text-xs font-semibold text-[#dac6ce]">
				Pilih Endpoint Katalog ({endpoints.length} tersedia)
			</label>
			<Select.NativeSelect
				id="pg-endpoint-select"
				value={selectedEndpointId}
				onchange={handleEndpointChange}
				disabled={sending}
			>
				<option value="">— Pilih endpoint atau ketik URL kustom di bawah —</option>
				{#each endpoints as ep (ep.id)}
					<option value={String(ep.id)}>
						[{ep.method}] {ep.path} — {ep.summary}
					</option>
				{/each}
			</Select.NativeSelect>
		</div>

		<!-- Method + Path + Send Form -->
		<form onsubmit={handleFormSubmit} class="space-y-3">
			<div class="flex flex-col gap-2 sm:flex-row">
				<Select.NativeSelect
					bind:value={method}
					aria-label="Metode HTTP"
					class="w-full shrink-0 font-mono font-bold sm:w-[116px]"
					disabled={sending}
				>
					{#each METHODS as m (m)}
						<option value={m}>{m}</option>
					{/each}
				</Select.NativeSelect>

				<Input
					bind:value={path}
					placeholder="/api/stats"
					aria-label="Path endpoint"
					class="min-w-0 flex-1 font-mono text-xs sm:text-sm"
					disabled={sending}
				/>

				<Button type="submit" disabled={sending} class="w-full shrink-0 sm:w-auto">
					{#if sending}
						<Loader2 class="size-4 animate-spin" />
						<span>Mengirim...</span>
					{:else}
						<Send class="size-4" />
						<span>Kirim Request</span>
					{/if}
				</Button>
			</div>

			<!-- Resolved URL Preview -->
			<div
				class="flex flex-wrap items-center gap-2 rounded-xl border border-[#ff2b5e]/20 bg-[#0d0408]/90 px-3 py-2 text-xs"
			>
				<MethodBadge {method} size="sm" />
				<code class="min-w-0 flex-1 break-all font-mono text-[#f3e4ea]">
					{resolvedPreview.url}
				</code>
			</div>

			{#if resolvedPreview.missingPathParams.length > 0}
				<div
					class="flex items-start gap-2 rounded-lg border border-amber-500/35 bg-amber-950/30 px-3 py-2 text-xs text-amber-200"
				>
					<AlertTriangle class="mt-0.5 size-3.5 shrink-0 text-amber-400" />
					<span>
						Parameter path belum diisi:
						<strong class="font-mono">
							{resolvedPreview.missingPathParams.map((p) => `{${p}}`).join(', ')}
						</strong>. Isi di tab Params agar URL valid.
					</span>
				</div>
			{/if}
		</form>

		<!-- Quick Insert API Key Helper -->
		<div
			class="flex flex-col gap-2.5 rounded-xl border border-[#ff2b5e]/20 bg-[#15060d]/85 p-3 sm:flex-row sm:items-center sm:justify-between"
		>
			<div class="flex min-w-0 items-center gap-2 text-xs text-[#dac6ce]">
				<KeyRound class="size-4 shrink-0 text-[#ff2b5e]" />
				<span class="font-medium">Sisipkan API Key Anda:</span>
			</div>

			{#if activeApiKeys.length > 0}
				<div class="flex flex-col gap-2 sm:flex-row sm:items-center">
					<Select.NativeSelect
						bind:value={chosenApiKeyId}
						aria-label="Pilih API Key pribadi"
						class="h-8 text-xs sm:w-48"
					>
						{#each activeApiKeys as key (key.id)}
							<option value={String(key.id)}>
								{key.name} ({key.key_value.slice(0, 12)}…)
							</option>
						{/each}
					</Select.NativeSelect>
					<Button variant="outline" size="sm" onclick={injectSelectedApiKey}>
						<Sparkles class="size-3.5 text-[#ff2b5e]" />
						<span>Sisipkan API Key</span>
					</Button>
				</div>
			{:else}
				<div class="flex flex-wrap items-center gap-2 text-xs text-[#9b808b]">
					<span>Belum ada API Key aktif.</span>
					<Button href="/profile" variant="outline" size="sm">Buat di Profil</Button>
				</div>
			{/if}
		</div>

		<!-- Config Sub-Tabs: Params | Headers | Body -->
		<Tabs.Root bind:value={configTab} class="w-full">
			<Tabs.List class="w-full sm:w-fit">
				<Tabs.Trigger value="params">
					<span>Params</span>
					{#if enabledParamsCount > 0}
						<span class="rounded-full bg-white/15 px-1.5 py-0.2 text-[10px]">
							{enabledParamsCount}
						</span>
					{/if}
				</Tabs.Trigger>
				<Tabs.Trigger value="headers">
					<span>Headers</span>
					{#if enabledHeadersCount > 0}
						<span class="rounded-full bg-white/15 px-1.5 py-0.2 text-[10px]">
							{enabledHeadersCount}
						</span>
					{/if}
				</Tabs.Trigger>
				<Tabs.Trigger value="body">
					<span>Body (JSON)</span>
					{#if body.trim()}
						<span class="size-1.5 rounded-full bg-emerald-400"></span>
					{/if}
				</Tabs.Trigger>
			</Tabs.List>

			<!-- PARAMS TAB -->
			<Tabs.Content value="params" class="space-y-3 pt-2">
				{#if params.length === 0}
					<div
						class="rounded-xl border border-dashed border-[#ff2b5e]/20 bg-[#0d0408]/60 p-4 text-center text-xs text-[#9b808b]"
					>
						Belum ada parameter path atau query. Klik tombol di bawah untuk menambahkan.
					</div>
				{:else}
					<div class="space-y-2">
						{#each params as row (row.id)}
							<div
								class="rounded-xl border border-white/10 bg-[#11050a]/90 p-2.5 transition-colors hover:border-[#ff2b5e]/30"
							>
								<div class="flex flex-wrap items-center gap-2">
									<input
										type="checkbox"
										bind:checked={row.enabled}
										aria-label="Aktifkan parameter"
										class="size-4 shrink-0 cursor-pointer accent-[#ff2b5e]"
									/>
									<Select.NativeSelect
										bind:value={row.location}
										aria-label="Lokasi parameter"
										class="h-8 w-[84px] shrink-0 px-2 py-1 text-xs"
									>
										<option value="query">query</option>
										<option value="path">path</option>
									</Select.NativeSelect>
									<Input
										bind:value={row.key}
										placeholder="nama_param"
										class="h-8 min-w-[110px] flex-1 font-mono text-xs"
									/>
									<Input
										bind:value={row.value}
										placeholder={row.location === 'path' ? 'nilai (mis. 1 / v1.0.0)' : 'nilai'}
										class="h-8 min-w-[120px] flex-1 font-mono text-xs"
									/>
									<Button
										variant="ghost"
										size="icon"
										class="size-8 shrink-0 text-[#9b808b] hover:text-rose-400"
										onclick={() => removeParamRow(row.id)}
										aria-label="Hapus parameter"
									>
										<Trash2 class="size-3.5" />
									</Button>
								</div>
								{#if row.description || row.required}
									<div class="mt-1.5 flex flex-wrap items-center gap-2 pl-6 text-[11px] text-[#9b808b]">
										{#if row.required}
											<span class="font-semibold text-[#fda4af]">Wajib</span>
										{/if}
										{#if row.type}
											<code class="rounded bg-white/5 px-1.5 py-0.5 font-mono text-[10px]">
												{row.type}
											</code>
										{/if}
										{#if row.description}
											<span>{row.description}</span>
										{/if}
									</div>
								{/if}
							</div>
						{/each}
					</div>
				{/if}

				<div class="flex flex-wrap gap-2">
					<Button variant="outline" size="sm" onclick={() => addParamRow('query')}>
						<Plus class="size-3.5" />
						<span>Tambah Query Param</span>
					</Button>
					<Button variant="secondary" size="sm" onclick={() => addParamRow('path')}>
						<Plus class="size-3.5" />
						<span>Tambah Path Param</span>
					</Button>
				</div>
			</Tabs.Content>

			<!-- HEADERS TAB -->
			<Tabs.Content value="headers" class="space-y-3 pt-2">
				{#if headers.length === 0}
					<div
						class="rounded-xl border border-dashed border-[#ff2b5e]/20 bg-[#0d0408]/60 p-4 text-center text-xs text-[#9b808b]"
					>
						Belum ada header kustom. Cookie sesi <code class="font-mono text-[#fda4af]">dxd_session</code> dikirim otomatis.
					</div>
				{:else}
					<div class="space-y-2">
						{#each headers as row (row.id)}
							<div
								class="rounded-xl border border-white/10 bg-[#11050a]/90 p-2.5 transition-colors hover:border-[#ff2b5e]/30"
							>
								<div class="flex flex-wrap items-center gap-2">
									<input
										type="checkbox"
										bind:checked={row.enabled}
										aria-label="Aktifkan header"
										class="size-4 shrink-0 cursor-pointer accent-[#ff2b5e]"
									/>
									<Input
										bind:value={row.key}
										placeholder="Header (mis. Authorization)"
										class="h-8 min-w-[120px] flex-1 font-mono text-xs"
									/>
									<Input
										bind:value={row.value}
										placeholder="Nilai header"
										class="h-8 min-w-[140px] flex-[1.3] font-mono text-xs"
									/>
									<Button
										variant="ghost"
										size="icon"
										class="size-8 shrink-0 text-[#9b808b] hover:text-rose-400"
										onclick={() => removeHeaderRow(row.id)}
										aria-label="Hapus header"
									>
										<Trash2 class="size-3.5" />
									</Button>
								</div>
								{#if row.description || row.required}
									<div class="mt-1.5 flex flex-wrap items-center gap-2 pl-6 text-[11px] text-[#9b808b]">
										{#if row.required}
											<span class="font-semibold text-[#fda4af]">Wajib</span>
										{/if}
										{#if row.description}
											<span>{row.description}</span>
										{/if}
									</div>
								{/if}
							</div>
						{/each}
					</div>
				{/if}

				<div class="flex flex-wrap items-center justify-between gap-2">
					<Button variant="outline" size="sm" onclick={addHeaderRow}>
						<Plus class="size-3.5" />
						<span>Tambah Header</span>
					</Button>
					<span class="text-[11px] text-[#7c646e]">
						Sesi login aktif ikut dikirim via <code class="font-mono">credentials: 'include'</code>.
					</span>
				</div>
			</Tabs.Content>

			<!-- BODY TAB -->
			<Tabs.Content value="body" class="space-y-3 pt-2">
				{#if method === 'GET' || method === 'HEAD'}
					<div
						class="rounded-lg border border-sky-500/30 bg-sky-950/30 px-3 py-2 text-xs text-sky-200"
					>
						Metode <strong>{method}</strong> tidak mengirimkan request body. Ubah metode ke
						<code class="font-mono">POST</code>, <code class="font-mono">PUT</code>, atau
						<code class="font-mono">PATCH</code> jika ingin mengirim payload JSON.
					</div>
				{/if}

				<div class="flex flex-wrap items-center justify-between gap-2">
					<div class="flex items-center gap-2 text-xs">
						{#if !body.trim()}
							<span class="text-[#9b808b]">Payload JSON (opsional)</span>
						{:else if jsonValidation.valid}
							<span class="inline-flex items-center gap-1 text-emerald-400">
								<CheckCircle2 class="size-3.5" />
								<span>JSON valid</span>
							</span>
						{:else}
							<span class="inline-flex items-center gap-1 text-amber-300">
								<AlertTriangle class="size-3.5" />
								<span>Sintaks JSON belum valid</span>
							</span>
						{/if}
					</div>

					<div class="flex items-center gap-1.5">
						<Button variant="outline" size="sm" onclick={formatBodyJson} disabled={!body.trim()}>
							<Braces class="size-3.5" />
							<span>Format JSON</span>
						</Button>
						<Button
							variant="ghost"
							size="sm"
							onclick={() => (body = '')}
							disabled={!body.trim()}
						>
							<Eraser class="size-3.5" />
							<span>Bersihkan</span>
						</Button>
					</div>
				</div>

				<Textarea
					bind:value={body}
					rows={9}
					placeholder={`{\n  "contoh": "nilai"\n}`}
					class="min-h-[200px] font-mono text-xs leading-relaxed"
					disabled={sending}
				/>

				{#if !jsonValidation.valid && jsonValidation.error}
					<p class="break-words text-xs text-amber-300">
						Detail galat: {jsonValidation.error}
					</p>
				{/if}
			</Tabs.Content>
		</Tabs.Root>
	</Card.Content>
</Card.Root>
