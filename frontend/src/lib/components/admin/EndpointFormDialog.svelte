<script lang="ts">
	import { Loader2, Sparkles } from 'lucide-svelte';
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Textarea } from '$lib/components/ui/textarea';
	import { Switch } from '$lib/components/ui/switch';
	import * as Select from '$lib/components/ui/select';
	import ParamListEditor from './ParamListEditor.svelte';
	import { formatJsonSafe } from '$lib/utils/format';
	import type { EndpointParamDoc, EndpointPayload, EndpointRecord } from '$lib/types/api';

	interface Props {
		open: boolean;
		editing: EndpointRecord | null;
		saving?: boolean;
		onSave: (payload: EndpointPayload) => Promise<void> | void;
	}

	let { open = $bindable(false), editing = null, saving = false, onSave }: Props = $props();

	let method = $state('GET');
	let path = $state('');
	let category = $state('');
	let summary = $state('');
	let description = $state('');
	let authRequired = $state(false);
	let status = $state<'active' | 'deprecated' | 'maintenance'>('active');
	let requestParams = $state<EndpointParamDoc[]>([]);
	let requestHeaders = $state<EndpointParamDoc[]>([]);
	let requestBody = $state('');
	let sampleResponse = $state('{\n  "success": true,\n  "data": {}\n}');
	let formError = $state('');

	$effect(() => {
		if (!open) return;
		formError = '';
		if (editing) {
			method = (editing.method || 'GET').toUpperCase();
			path = editing.path || '';
			category = editing.category || '';
			summary = editing.summary || '';
			description = editing.description || '';
			authRequired = Boolean(editing.auth_required);
			status =
				editing.status === 'deprecated' || editing.status === 'maintenance'
					? editing.status
					: 'active';
			requestParams = (editing.request_params ?? []).map((p) => ({ ...p }));
			requestHeaders = (editing.request_headers ?? []).map((h) => ({ ...h, in: 'header' }));
			requestBody = editing.request_body ?? '';
			sampleResponse = editing.sample_response || '{\n  "success": true,\n  "data": {}\n}';
		} else {
			method = 'GET';
			path = '/api/';
			category = 'Umum';
			summary = '';
			description = '';
			authRequired = false;
			status = 'active';
			requestParams = [];
			requestHeaders = [];
			requestBody = '';
			sampleResponse = '{\n  "success": true,\n  "data": {}\n}';
		}
	});

	function formatFieldJson(field: 'body' | 'response') {
		if (field === 'body' && requestBody.trim()) {
			requestBody = formatJsonSafe(requestBody);
		}
		if (field === 'response' && sampleResponse.trim()) {
			sampleResponse = formatJsonSafe(sampleResponse);
		}
	}

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		formError = '';

		const cleanPath = path.trim();
		if (!cleanPath.startsWith('/')) {
			formError = 'Path endpoint wajib diawali dengan karakter "/".';
			return;
		}
		if (!category.trim() || !summary.trim()) {
			formError = 'Kategori dan ringkasan endpoint wajib diisi.';
			return;
		}

		const cleanParams = requestParams
			.filter((p) => p.name.trim().length > 0)
			.map((p) => ({
				name: p.name.trim(),
				in: p.in === 'path' ? ('path' as const) : ('query' as const),
				type: p.type || 'string',
				required: Boolean(p.required),
				description: p.description.trim()
			}));

		const cleanHeaders = requestHeaders
			.filter((h) => h.name.trim().length > 0)
			.map((h) => ({
				name: h.name.trim(),
				in: 'header' as const,
				type: h.type || 'string',
				required: Boolean(h.required),
				description: h.description.trim()
			}));

		const payload: EndpointPayload = {
			method: method.trim().toUpperCase(),
			path: cleanPath,
			category: category.trim(),
			summary: summary.trim(),
			description: description.trim() || summary.trim(),
			auth_required: authRequired,
			status,
			request_params: cleanParams,
			request_headers: cleanHeaders,
			request_body: requestBody.trim(),
			sample_response: sampleResponse.trim() || '{\n  "success": true,\n  "data": {}\n}'
		};

		await onSave(payload);
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="max-w-3xl max-h-[88vh] overflow-y-auto">
		<Dialog.Header>
			<Dialog.Title>
				{editing ? `Edit Endpoint #${editing.id}` : 'Tambah API Endpoint Baru'}
			</Dialog.Title>
			<Dialog.Description>
				Lengkapi definisi kontrak endpoint, parameter, header, dan contoh respons JSON.
			</Dialog.Description>
		</Dialog.Header>

		<form onsubmit={handleSubmit} class="space-y-4">
			{#if formError}
				<div class="rounded-lg border border-rose-500/45 bg-rose-500/15 px-3.5 py-2.5 text-xs text-rose-200">
					{formError}
				</div>
			{/if}

			<div class="grid grid-cols-1 gap-3 sm:grid-cols-12">
				<div class="space-y-1.5 sm:col-span-3">
					<Label for="ep-method">Metode HTTP *</Label>
					<Select.NativeSelect id="ep-method" bind:value={method}>
						<option value="GET">GET</option>
						<option value="POST">POST</option>
						<option value="PUT">PUT</option>
						<option value="PATCH">PATCH</option>
						<option value="DELETE">DELETE</option>
					</Select.NativeSelect>
				</div>

				<div class="space-y-1.5 sm:col-span-6">
					<Label for="ep-path">Path Endpoint *</Label>
					<Input
						id="ep-path"
						bind:value={path}
						placeholder="/api/docs/endpoints/{'{id}'}"
						class="font-mono"
						required
					/>
				</div>

				<div class="space-y-1.5 sm:col-span-3">
					<Label for="ep-status">Status *</Label>
					<Select.NativeSelect id="ep-status" bind:value={status}>
						<option value="active">Aktif</option>
						<option value="deprecated">Deprecated</option>
						<option value="maintenance">Maintenance</option>
					</Select.NativeSelect>
				</div>
			</div>

			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
				<div class="space-y-1.5">
					<Label for="ep-category">Kategori *</Label>
					<Input
						id="ep-category"
						bind:value={category}
						placeholder="Sistem, Autentikasi, Profil, Dokumentasi..."
						required
					/>
				</div>

				<div class="space-y-1.5">
					<Label for="ep-summary">Ringkasan Singkat *</Label>
					<Input
						id="ep-summary"
						bind:value={summary}
						placeholder="Ringkasan fungsi endpoint..."
						required
					/>
				</div>
			</div>

			<div class="space-y-1.5">
				<Label for="ep-desc">Deskripsi Lengkap</Label>
				<Textarea
					id="ep-desc"
					bind:value={description}
					rows={2}
					placeholder="Jelaskan detail perilaku endpoint, izin akses, atau catatan penting..."
				/>
			</div>

			<div class="flex items-center justify-between gap-3 rounded-xl border border-white/10 bg-[#12050a]/80 px-4 py-3">
				<div>
					<p class="text-xs font-semibold text-white">Memerlukan Autentikasi</p>
					<p class="text-[11px] text-[#9b808b]">
						Aktifkan bila endpoint membutuhkan sesi login atau header Authorization Bearer API Key.
					</p>
				</div>
				<Switch bind:checked={authRequired} aria-label="Memerlukan Autentikasi" />
			</div>

			<!-- Dynamic Parameters -->
			<ParamListEditor
				bind:items={requestParams}
				mode="params"
				title="Request Parameters (Query / Path)"
				emptyHint="Tidak ada parameter query atau path."
			/>

			<!-- Dynamic Headers -->
			<ParamListEditor
				bind:items={requestHeaders}
				mode="headers"
				title="Request Headers"
				emptyHint="Tidak ada header khusus."
			/>

			<!-- Request Body & Sample Response -->
			<div class="grid grid-cols-1 gap-3 lg:grid-cols-2">
				<div class="space-y-1.5">
					<div class="flex items-center justify-between gap-2">
						<Label for="ep-body">Contoh Request Body (JSON)</Label>
						<button
							type="button"
							onclick={() => formatFieldJson('body')}
							class="inline-flex cursor-pointer items-center gap-1 text-[11px] font-medium text-[#fda4af] hover:text-white"
						>
							<Sparkles class="size-3" />
							Rapikan JSON
						</button>
					</div>
					<Textarea
						id="ep-body"
						bind:value={requestBody}
						rows={5}
						class="font-mono text-xs"
						placeholder={'Kosongkan jika GET / tanpa body.\nContoh: {"name": "Production Key"}'}
					/>
				</div>

				<div class="space-y-1.5">
					<div class="flex items-center justify-between gap-2">
						<Label for="ep-sample">Contoh Response (JSON)</Label>
						<button
							type="button"
							onclick={() => formatFieldJson('response')}
							class="inline-flex cursor-pointer items-center gap-1 text-[11px] font-medium text-[#fda4af] hover:text-white"
						>
							<Sparkles class="size-3" />
							Rapikan JSON
						</button>
					</div>
					<Textarea
						id="ep-sample"
						bind:value={sampleResponse}
						rows={5}
						class="font-mono text-xs"
						placeholder={'{\n  "success": true,\n  "data": {}\n}'}
					/>
				</div>
			</div>

			<Dialog.Footer class="pt-2">
				<Button type="button" variant="outline" onclick={() => (open = false)} disabled={saving}>
					Batal
				</Button>
				<Button type="submit" disabled={saving}>
					{#if saving}
						<Loader2 class="size-4 animate-spin" />
					{/if}
					{editing ? 'Simpan Perubahan' : 'Simpan Endpoint'}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
