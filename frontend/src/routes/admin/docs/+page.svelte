<script lang="ts">
	import { onMount } from 'svelte';
	import {
		BookOpen,
		Clock,
		Loader2,
		Pencil,
		Plus,
		RefreshCw,
		Save,
		Trash2
	} from 'lucide-svelte';
	import { adminApi, ApiError } from '$lib/api';
	import type { DocArticlePayload, DocArticleRecord } from '$lib/types/api';
	import PageHero from '$lib/components/PageHero.svelte';
	import SearchInput from '$lib/components/SearchInput.svelte';
	import MarkdownView from '$lib/components/MarkdownView.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import MarkdownToolbar from '$lib/components/admin/MarkdownToolbar.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Textarea } from '$lib/components/ui/textarea';
	import { Badge } from '$lib/components/ui/badge';
	import * as Select from '$lib/components/ui/select';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Tabs from '$lib/components/ui/tabs';
	import { toast } from '$lib/components/ui/sonner';
	import { formatDateTimeId } from '$lib/utils/format';

	let docs = $state<DocArticleRecord[]>([]);
	let loading = $state(true);
	let errorMessage = $state('');

	let searchQuery = $state('');
	let categoryFilter = $state('all');

	// Create / Edit Dialog
	let formOpen = $state(false);
	let saving = $state(false);
	let editingDoc = $state<DocArticleRecord | null>(null);
	let slug = $state('');
	let title = $state('');
	let category = $state('Panduan Dasar');
	let version = $state('v1.0.0');
	let content = $state('');
	let editorTab = $state<'editor' | 'preview'>('editor');
	let contentTextarea = $state<HTMLTextAreaElement | null>(null);
	let formError = $state('');

	// Delete Confirm
	let deleteOpen = $state(false);
	let deleteLoading = $state(false);
	let deletingDoc = $state<DocArticleRecord | null>(null);

	async function loadDocs() {
		loading = true;
		errorMessage = '';
		try {
			docs = await adminApi.listAdminDocs();
		} catch (err) {
			errorMessage =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat artikel dokumentasi.';
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		loadDocs();
	});

	const categories = $derived.by(() => {
		const set = new Set<string>();
		for (const d of docs) {
			if (d.category?.trim()) set.add(d.category.trim());
		}
		return Array.from(set).sort((a, b) => a.localeCompare(b, 'id'));
	});

	const filteredDocs = $derived.by(() => {
		const q = searchQuery.trim().toLowerCase();
		return docs.filter((d) => {
			if (categoryFilter !== 'all' && d.category !== categoryFilter) return false;
			if (q) {
				const haystack = `${d.slug} ${d.title} ${d.category} ${d.version} ${d.content}`.toLowerCase();
				if (!haystack.includes(q)) return false;
			}
			return true;
		});
	});

	function openCreate() {
		editingDoc = null;
		slug = '';
		title = '';
		category = 'Panduan Dasar';
		version = 'v1.0.0';
		content = '';
		editorTab = 'editor';
		formError = '';
		formOpen = true;
	}

	function openEdit(doc: DocArticleRecord) {
		editingDoc = doc;
		slug = doc.slug;
		title = doc.title;
		category = doc.category;
		version = doc.version || 'v1.0.0';
		content = doc.content;
		editorTab = 'editor';
		formError = '';
		formOpen = true;
	}

	function openDelete(doc: DocArticleRecord) {
		deletingDoc = doc;
		deleteOpen = true;
	}

	function autoSlugFromTitle() {
		if (editingDoc || slug.trim()) return;
		slug = title
			.toLowerCase()
			.trim()
			.replace(/[^a-z0-9\s-]/g, '')
			.replace(/\s+/g, '-')
			.replace(/-+/g, '-');
	}

	async function handleSave(e: SubmitEvent) {
		e.preventDefault();
		formError = '';

		const cleanSlug = slug.trim().toLowerCase().replace(/^\/+/, '');
		if (!cleanSlug || !title.trim() || !category.trim() || !content.trim()) {
			formError = 'Slug, judul, kategori, dan isi dokumentasi wajib diisi.';
			return;
		}

		const payload: DocArticlePayload = {
			slug: cleanSlug,
			title: title.trim(),
			category: category.trim(),
			version: version.trim() || 'v1.0.0',
			content: content.trim()
		};

		saving = true;
		try {
			if (editingDoc) {
				await adminApi.updateAdminDoc(editingDoc.id, payload);
				toast.success(`Artikel "${payload.title}" berhasil diperbarui.`);
			} else {
				await adminApi.createAdminDoc(payload);
				toast.success(`Artikel "${payload.title}" berhasil dipublikasikan.`);
			}
			formOpen = false;
			await loadDocs();
		} catch (err) {
			formError = err instanceof Error ? err.message : 'Gagal menyimpan artikel dokumentasi.';
			toast.error(formError);
		} finally {
			saving = false;
		}
	}

	async function handleDeleteConfirm() {
		if (!deletingDoc) return;
		deleteLoading = true;
		try {
			await adminApi.deleteAdminDoc(deletingDoc.id);
			toast.success(`Artikel "${deletingDoc.title}" telah dihapus.`);
			deleteOpen = false;
			deletingDoc = null;
			await loadDocs();
		} catch (err) {
			toast.error(err instanceof Error ? err.message : 'Gagal menghapus artikel.');
		} finally {
			deleteLoading = false;
		}
	}
</script>

<svelte:head>
	<title>Konten Dokumentasi — Admin High School DxD API</title>
</svelte:head>

<div class="space-y-6">
	<PageHero
		eyebrow="Admin / Dokumentasi"
		title="Konten"
		accentTitle="Dokumentasi"
		subtitle="Kelola artikel panduan, referensi autentikasi, dan catatan teknis yang tampil pada portal developer."
		image="/images/hero-akeno.png"
	>
		{#snippet actions()}
			<Button size="sm" onclick={openCreate}>
				<Plus class="size-4" />
				Tambah Artikel
			</Button>
			<Button variant="outline" size="sm" onclick={loadDocs} disabled={loading}>
				<RefreshCw class="size-3.5 {loading ? 'animate-spin' : ''}" />
				Refresh
			</Button>
		{/snippet}
	</PageHero>

	<!-- Filter Bar -->
	<div class="dxd-card rounded-2xl p-4">
		<div class="grid grid-cols-1 gap-3 sm:grid-cols-12">
			<div class="sm:col-span-8">
				<SearchInput
					bind:value={searchQuery}
					placeholder="Cari judul artikel, slug, atau konten dokumentasi..."
				/>
			</div>
			<div class="sm:col-span-4">
				<Select.NativeSelect bind:value={categoryFilter} aria-label="Filter Kategori Artikel">
					<option value="all">Semua Kategori ({docs.length})</option>
					{#each categories as cat (cat)}
						<option value={cat}>{cat}</option>
					{/each}
				</Select.NativeSelect>
			</div>
		</div>
	</div>

	{#if loading && docs.length === 0}
		<LoadingState variant="table" count={4} />
	{:else if errorMessage && docs.length === 0}
		<ErrorState message={errorMessage} onRetry={loadDocs} />
	{:else if filteredDocs.length === 0}
		<EmptyState
			icon={BookOpen}
			title="Belum Ada Artikel Dokumentasi"
			description={searchQuery || categoryFilter !== 'all'
				? 'Tidak ada artikel yang cocok dengan pencarian Anda.'
				: 'Tambahkan artikel panduan pertama untuk membantu developer memahami API.'}
		>
			{#snippet action()}
				{#if searchQuery || categoryFilter !== 'all'}
					<Button
						variant="outline"
						size="sm"
						onclick={() => {
							searchQuery = '';
							categoryFilter = 'all';
						}}
					>
						Reset Filter
					</Button>
				{/if}
				<Button size="sm" onclick={openCreate}>
					<Plus class="size-4" />
					Tambah Artikel
				</Button>
			{/snippet}
		</EmptyState>
	{:else}
		<div class="grid grid-cols-1 gap-4">
			{#each filteredDocs as doc (doc.id)}
				<article class="dxd-card rounded-2xl p-5 space-y-3.5">
					<div class="flex flex-col justify-between gap-3 sm:flex-row sm:items-start">
						<div class="min-w-0 space-y-1.5">
							<div class="flex flex-wrap items-center gap-2">
								<Badge variant="default">{doc.category}</Badge>
								<span class="rounded-md border border-white/10 bg-[#12050a] px-2 py-0.5 font-mono text-[11px] text-[#fda4af]">
									/{doc.slug}
								</span>
								<Badge variant="secondary">{doc.version || 'v1.0.0'}</Badge>
							</div>
							<h3 class="text-base font-bold text-white">{doc.title}</h3>
							<p class="inline-flex items-center gap-1.5 text-[11px] text-[#9b808b]">
								<Clock class="size-3" />
								Diperbarui: {formatDateTimeId(doc.updated_at)}
							</p>
						</div>

						<div class="flex shrink-0 items-center gap-2">
							<Button variant="secondary" size="sm" onclick={() => openEdit(doc)}>
								<Pencil class="size-3.5" /> Edit
							</Button>
							<Button
								variant="ghost"
								size="sm"
								class="text-rose-300 hover:bg-rose-500/15 hover:text-rose-200"
								onclick={() => openDelete(doc)}
							>
								<Trash2 class="size-3.5" /> Hapus
							</Button>
						</div>
					</div>

					<div class="rounded-xl border border-white/8 bg-[#100409]/80 p-4">
						<MarkdownView content={doc.content} class="text-xs sm:text-sm" />
					</div>
				</article>
			{/each}
		</div>
	{/if}
</div>

<!-- Create / Edit Doc Article Dialog -->
<Dialog.Root bind:open={formOpen}>
	<Dialog.Content class="max-w-2xl max-h-[88vh] overflow-y-auto">
		<Dialog.Header>
			<Dialog.Title>
				{editingDoc ? `Edit Artikel #${editingDoc.id}` : 'Tambah Artikel Dokumentasi'}
			</Dialog.Title>
			<Dialog.Description>
				Tulis artikel dokumentasi dengan format Markdown dan pratinjau langsung sebelum menyimpan.
			</Dialog.Description>
		</Dialog.Header>

		<form onsubmit={handleSave} class="space-y-4">
			{#if formError}
				<div class="rounded-lg border border-rose-500/45 bg-rose-500/15 px-3 py-2 text-xs text-rose-200">
					{formError}
				</div>
			{/if}

			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
				<div class="space-y-1.5">
					<Label for="doc-title">Judul Artikel *</Label>
					<Input
						id="doc-title"
						bind:value={title}
						onblur={autoSlugFromTitle}
						placeholder="Panduan Autentikasi API Key"
						required
					/>
				</div>

				<div class="space-y-1.5">
					<Label for="doc-slug">Slug URL *</Label>
					<Input
						id="doc-slug"
						bind:value={slug}
						placeholder="panduan-autentikasi"
						class="font-mono"
						required
					/>
				</div>
			</div>

			<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
				<div class="space-y-1.5">
					<Label for="doc-category">Kategori *</Label>
					<Input
						id="doc-category"
						bind:value={category}
						placeholder="Panduan Dasar, Autentikasi, Rate Limit..."
						required
					/>
				</div>

				<div class="space-y-1.5">
					<Label for="doc-version">Versi</Label>
					<Input id="doc-version" bind:value={version} placeholder="v1.0.0" class="font-mono" />
				</div>
			</div>

			<div class="space-y-1.5">
				<Label>Isi Dokumentasi (Markdown) *</Label>
				<Tabs.Root bind:value={editorTab}>
					<Tabs.List class="w-full">
						<Tabs.Trigger value="editor" class="flex-1 text-xs">Editor</Tabs.Trigger>
						<Tabs.Trigger value="preview" class="flex-1 text-xs">Preview</Tabs.Trigger>
					</Tabs.List>

					<Tabs.Content value="editor" class="mt-2">
						<MarkdownToolbar bind:value={content} textareaEl={contentTextarea} />
						<Textarea
							bind:ref={contentTextarea}
							bind:value={content}
							rows={9}
							class="rounded-t-none font-mono text-xs leading-relaxed"
							placeholder={'## Cara Menggunakan API Key\nSertakan header `Authorization: Bearer dxd_live_...` pada permintaan Anda.'}
							required
						/>
					</Tabs.Content>

					<Tabs.Content value="preview" class="mt-2">
						<div class="max-h-72 min-h-[210px] overflow-y-auto rounded-lg border border-white/12 bg-[#12050a] p-4">
							{#if content.trim()}
								<MarkdownView {content} class="text-sm" />
							{:else}
								<p class="text-xs italic text-[#8f727e]">Belum ada konten untuk dipratinjau.</p>
							{/if}
						</div>
					</Tabs.Content>
				</Tabs.Root>
			</div>

			<Dialog.Footer class="pt-2">
				<Button type="button" variant="outline" onclick={() => (formOpen = false)} disabled={saving}>
					Batal
				</Button>
				<Button type="submit" disabled={saving}>
					{#if saving}
						<Loader2 class="size-4 animate-spin" />
					{:else}
						<Save class="size-4" />
					{/if}
					{editingDoc ? 'Simpan Perubahan' : 'Publikasikan Artikel'}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

<ConfirmDialog
	bind:open={deleteOpen}
	title="Hapus Artikel Dokumentasi?"
	description={deletingDoc
		? `Artikel "${deletingDoc.title}" (/${deletingDoc.slug}) akan dihapus permanen dari portal dokumentasi.`
		: ''}
	confirmLabel="Hapus Artikel"
	destructive={true}
	loading={deleteLoading}
	onConfirm={handleDeleteConfirm}
/>
