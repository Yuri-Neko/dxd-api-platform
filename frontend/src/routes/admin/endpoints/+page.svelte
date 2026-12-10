<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Code2,
		ExternalLink,
		Lock,
		Pencil,
		Plus,
		RefreshCw,
		Trash2,
		Unlock
	} from 'lucide-svelte';
	import { adminApi, ApiError } from '$lib/api';
	import type { EndpointPayload, EndpointRecord } from '$lib/types/api';
	import PageHero from '$lib/components/PageHero.svelte';
	import SearchInput from '$lib/components/SearchInput.svelte';
	import MethodBadge from '$lib/components/MethodBadge.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import EndpointFormDialog from '$lib/components/admin/EndpointFormDialog.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import * as Select from '$lib/components/ui/select';
	import * as Table from '$lib/components/ui/table';
	import { toast } from '$lib/components/ui/sonner';

	let endpoints = $state<EndpointRecord[]>([]);
	let loading = $state(true);
	let errorMessage = $state('');

	let searchQuery = $state('');
	let categoryFilter = $state('all');
	let methodFilter = $state('all');
	let statusFilter = $state('all');
	let currentPage = $state(1);
	const pageSize = 10;

	let formOpen = $state(false);
	let formSaving = $state(false);
	let editingEndpoint = $state<EndpointRecord | null>(null);

	let deleteOpen = $state(false);
	let deleteLoading = $state(false);
	let deletingEndpoint = $state<EndpointRecord | null>(null);

	async function loadEndpoints() {
		loading = true;
		errorMessage = '';
		try {
			endpoints = await adminApi.listAdminEndpoints();
		} catch (err) {
			errorMessage =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat daftar endpoint.';
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		loadEndpoints();
	});

	const categories = $derived.by(() => {
		const set = new Set<string>();
		for (const ep of endpoints) {
			if (ep.category?.trim()) set.add(ep.category.trim());
		}
		return Array.from(set).sort((a, b) => a.localeCompare(b, 'id'));
	});

	const filteredEndpoints = $derived.by(() => {
		const q = searchQuery.trim().toLowerCase();
		return endpoints.filter((ep) => {
			if (categoryFilter !== 'all' && ep.category !== categoryFilter) return false;
			if (methodFilter !== 'all' && ep.method.toUpperCase() !== methodFilter) return false;
			if (statusFilter !== 'all' && ep.status !== statusFilter) return false;
			if (q) {
				const haystack = `${ep.method} ${ep.path} ${ep.category} ${ep.summary} ${ep.description}`.toLowerCase();
				if (!haystack.includes(q)) return false;
			}
			return true;
		});
	});

	const paginatedEndpoints = $derived.by(() => {
		const start = (currentPage - 1) * pageSize;
		return filteredEndpoints.slice(start, start + pageSize);
	});

	$effect(() => {
		const maxPage = Math.max(1, Math.ceil(filteredEndpoints.length / pageSize));
		if (currentPage > maxPage) {
			currentPage = maxPage;
		}
	});

	function openCreate() {
		editingEndpoint = null;
		formOpen = true;
	}

	function openEdit(ep: EndpointRecord) {
		editingEndpoint = ep;
		formOpen = true;
	}

	function openDelete(ep: EndpointRecord) {
		deletingEndpoint = ep;
		deleteOpen = true;
	}

	async function handleSaveEndpoint(payload: EndpointPayload) {
		formSaving = true;
		try {
			if (editingEndpoint) {
				await adminApi.updateAdminEndpoint(editingEndpoint.id, payload);
				toast.success(`Endpoint ${payload.method} ${payload.path} berhasil diperbarui.`);
			} else {
				await adminApi.createAdminEndpoint(payload);
				toast.success(`Endpoint ${payload.method} ${payload.path} berhasil ditambahkan.`);
			}
			formOpen = false;
			await loadEndpoints();
		} catch (err) {
			toast.error(err instanceof Error ? err.message : 'Gagal menyimpan endpoint.');
		} finally {
			formSaving = false;
		}
	}

	async function handleDeleteConfirm() {
		if (!deletingEndpoint) return;
		deleteLoading = true;
		try {
			await adminApi.deleteAdminEndpoint(deletingEndpoint.id);
			toast.success(`Endpoint ${deletingEndpoint.method} ${deletingEndpoint.path} telah dihapus.`);
			deleteOpen = false;
			deletingEndpoint = null;
			await loadEndpoints();
		} catch (err) {
			toast.error(err instanceof Error ? err.message : 'Gagal menghapus endpoint.');
		} finally {
			deleteLoading = false;
		}
	}
</script>

<svelte:head>
	<title>Manajemen API Endpoint — Admin High School DxD API</title>
</svelte:head>

<div class="space-y-6">
	<PageHero
		eyebrow="Admin / Katalog API"
		title="Manajemen"
		accentTitle="API Endpoint"
		subtitle="Atur daftar endpoint, parameter, header, body, contoh respons JSON, dan status ketersediaan API."
		image="/images/hero-akeno.png"
	>
		{#snippet actions()}
			<Button size="sm" onclick={openCreate}>
				<Plus class="size-4" />
				Tambah Endpoint
			</Button>
			<Button variant="outline" size="sm" onclick={loadEndpoints} disabled={loading}>
				<RefreshCw class="size-3.5 {loading ? 'animate-spin' : ''}" />
				Refresh
			</Button>
		{/snippet}
	</PageHero>

	<!-- Filter Bar -->
	<div class="dxd-card rounded-2xl p-4">
		<div class="grid grid-cols-1 gap-3 md:grid-cols-12">
			<div class="md:col-span-5">
				<SearchInput
					bind:value={searchQuery}
					placeholder="Cari path, ringkasan, atau kategori endpoint..."
					onSubmit={() => (currentPage = 1)}
				/>
			</div>
			<div class="md:col-span-3">
				<Select.NativeSelect
					bind:value={categoryFilter}
					onchange={() => (currentPage = 1)}
					aria-label="Filter Kategori"
				>
					<option value="all">Semua Kategori ({endpoints.length})</option>
					{#each categories as cat (cat)}
						<option value={cat}>{cat}</option>
					{/each}
				</Select.NativeSelect>
			</div>
			<div class="md:col-span-2">
				<Select.NativeSelect
					bind:value={methodFilter}
					onchange={() => (currentPage = 1)}
					aria-label="Filter Metode"
				>
					<option value="all">Semua Metode</option>
					<option value="GET">GET</option>
					<option value="POST">POST</option>
					<option value="PUT">PUT</option>
					<option value="PATCH">PATCH</option>
					<option value="DELETE">DELETE</option>
				</Select.NativeSelect>
			</div>
			<div class="md:col-span-2">
				<Select.NativeSelect
					bind:value={statusFilter}
					onchange={() => (currentPage = 1)}
					aria-label="Filter Status"
				>
					<option value="all">Semua Status</option>
					<option value="active">Aktif</option>
					<option value="deprecated">Deprecated</option>
					<option value="maintenance">Maintenance</option>
				</Select.NativeSelect>
			</div>
		</div>
	</div>

	{#if loading && endpoints.length === 0}
		<LoadingState variant="table" count={6} />
	{:else if errorMessage && endpoints.length === 0}
		<ErrorState message={errorMessage} onRetry={loadEndpoints} />
	{:else if filteredEndpoints.length === 0}
		<EmptyState
			icon={Code2}
			title="Belum Ada Endpoint Cocok"
			description={searchQuery || categoryFilter !== 'all' || methodFilter !== 'all' || statusFilter !== 'all'
				? 'Ubah kata kunci atau filter untuk menampilkan katalog endpoint.'
				: 'Tambahkan endpoint API pertama untuk ditampilkan di dokumentasi.'}
		>
			{#snippet action()}
				{#if searchQuery || categoryFilter !== 'all' || methodFilter !== 'all' || statusFilter !== 'all'}
					<Button
						variant="outline"
						size="sm"
						onclick={() => {
							searchQuery = '';
							categoryFilter = 'all';
							methodFilter = 'all';
							statusFilter = 'all';
							currentPage = 1;
						}}
					>
						Reset Filter
					</Button>
				{/if}
				<Button size="sm" onclick={openCreate}>
					<Plus class="size-4" />
					Tambah Endpoint
				</Button>
			{/snippet}
		</EmptyState>
	{:else}
		<!-- Mobile Cards (< md) -->
		<div class="space-y-3 md:hidden">
			{#each paginatedEndpoints as ep (ep.id)}
				<div class="dxd-card rounded-2xl p-4 space-y-3">
					<div class="flex items-start justify-between gap-2">
						<div class="flex flex-wrap items-center gap-2">
							<MethodBadge method={ep.method} />
							<Badge variant="secondary">{ep.category}</Badge>
						</div>
						<StatusBadge status={ep.status} dot={true} />
					</div>

					<p class="break-all font-mono text-xs font-semibold text-white">{ep.path}</p>
					<p class="text-xs text-[#dac6ce]">{ep.summary}</p>

					<div class="flex flex-wrap items-center gap-2 text-[11px] text-[#9b808b]">
						<Badge variant={ep.auth_required ? 'default' : 'outline'}>
							{#if ep.auth_required}
								<Lock class="size-3" /> Auth Wajib
							{:else}
								<Unlock class="size-3" /> Publik
							{/if}
						</Badge>
						<span>{ep.request_params.length} param • {ep.request_headers.length} header</span>
					</div>

					<div class="flex flex-wrap items-center gap-2 border-t border-white/10 pt-3">
						<Button variant="secondary" size="sm" onclick={() => openEdit(ep)}>
							<Pencil class="size-3.5" /> Edit
						</Button>
						<Button variant="outline" size="sm" href="/endpoints/{ep.id}">
							<ExternalLink class="size-3.5" /> Lihat Docs
						</Button>
						<Button
							variant="ghost"
							size="sm"
							class="text-rose-300 hover:bg-rose-500/15 hover:text-rose-200"
							onclick={() => openDelete(ep)}
						>
							<Trash2 class="size-3.5" /> Hapus
						</Button>
					</div>
				</div>
			{/each}
		</div>

		<!-- Desktop Table (>= md) -->
		<div class="dxd-card hidden rounded-2xl p-4 md:block">
			<Table.Root>
				<Table.Header>
					<Table.Row>
						<Table.Head class="w-24">Metode</Table.Head>
						<Table.Head>Path</Table.Head>
						<Table.Head>Kategori</Table.Head>
						<Table.Head>Ringkasan</Table.Head>
						<Table.Head>Auth</Table.Head>
						<Table.Head>Status</Table.Head>
						<Table.Head class="text-right">Aksi</Table.Head>
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each paginatedEndpoints as ep (ep.id)}
						<Table.Row>
							<Table.Cell>
								<MethodBadge method={ep.method} />
							</Table.Cell>
							<Table.Cell class="max-w-[230px] truncate font-mono text-xs font-medium text-white" title={ep.path}>
								{ep.path}
							</Table.Cell>
							<Table.Cell>
								<Badge variant="secondary">{ep.category}</Badge>
							</Table.Cell>
							<Table.Cell class="max-w-[260px] truncate text-xs text-[#dac6ce]" title={ep.summary}>
								{ep.summary}
							</Table.Cell>
							<Table.Cell>
								{#if ep.auth_required}
									<Badge variant="default">
										<Lock class="size-3" /> Bearer
									</Badge>
								{:else}
									<Badge variant="outline">
										<Unlock class="size-3" /> Publik
									</Badge>
								{/if}
							</Table.Cell>
							<Table.Cell>
								<StatusBadge status={ep.status} dot={true} />
							</Table.Cell>
							<Table.Cell class="text-right">
								<div class="inline-flex items-center justify-end gap-1">
									<Button
										variant="ghost"
										size="icon"
										title="Edit Endpoint"
										aria-label="Edit Endpoint"
										onclick={() => openEdit(ep)}
									>
										<Pencil class="size-3.5" />
									</Button>
									<Button
										variant="ghost"
										size="icon"
										href="/endpoints/{ep.id}"
										title="Lihat Halaman Docs"
										aria-label="Lihat Halaman Docs"
									>
										<ExternalLink class="size-3.5" />
									</Button>
									<Button
										variant="ghost"
										size="icon"
										class="text-rose-300 hover:bg-rose-500/15 hover:text-rose-200"
										title="Hapus Endpoint"
										aria-label="Hapus Endpoint"
										onclick={() => openDelete(ep)}
									>
										<Trash2 class="size-3.5" />
									</Button>
								</div>
							</Table.Cell>
						</Table.Row>
					{/each}
				</Table.Body>
			</Table.Root>
		</div>

		<Pagination
			page={currentPage}
			totalItems={filteredEndpoints.length}
			{pageSize}
			onPageChange={(p) => (currentPage = p)}
		/>
	{/if}
</div>

<EndpointFormDialog
	bind:open={formOpen}
	editing={editingEndpoint}
	saving={formSaving}
	onSave={handleSaveEndpoint}
/>

<ConfirmDialog
	bind:open={deleteOpen}
	title="Hapus API Endpoint?"
	description={deletingEndpoint
		? `Endpoint ${deletingEndpoint.method} ${deletingEndpoint.path} akan dihapus dari katalog dokumentasi.`
		: ''}
	confirmLabel="Hapus Endpoint"
	destructive={true}
	loading={deleteLoading}
	onConfirm={handleDeleteConfirm}
/>
