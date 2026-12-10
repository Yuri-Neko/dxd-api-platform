<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Calendar,
		Copy,
		ExternalLink,
		FileText,
		History,
		Loader2,
		Pencil,
		Plus,
		RefreshCw,
		Save,
		Shield,
		Sparkles,
		Star,
		Trash2,
		TrendingUp,
		Wrench,
		X
	} from 'lucide-svelte';
	import { adminApi, ApiError, resolveAssetUrl } from '$lib/api';
	import {
		CHANGELOG_CATEGORIES,
		type ChangelogPayload,
		type ChangelogRecord,
		type ChangelogStatus
	} from '$lib/types/api';
	import PageHero from '$lib/components/PageHero.svelte';
	import SearchInput from '$lib/components/SearchInput.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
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
	import * as Select from '$lib/components/ui/select';
	import * as Tabs from '$lib/components/ui/tabs';
	import { toast } from '$lib/components/ui/sonner';
	import { formatDateId } from '$lib/utils/format';

	const COVER_OPTIONS = [
		{ path: '/images/cover-rias.png', file: 'cover-rias.png', label: 'Rias Gremory' },
		{ path: '/images/cover-akeno.png', file: 'cover-akeno.png', label: 'Akeno Himejima' },
		{ path: '/images/cover-asia.png', file: 'cover-asia.png', label: 'Asia Argento' },
		{ path: '/images/cover-koneko.png', file: 'cover-koneko.png', label: 'Koneko Toujou' }
	];

	function todayYmd(): string {
		const now = new Date();
		const yyyy = now.getFullYear();
		const mm = String(now.getMonth() + 1).padStart(2, '0');
		const dd = String(now.getDate()).padStart(2, '0');
		return `${yyyy}-${mm}-${dd}`;
	}

	function normalizeCoverChoice(cover: string | null | undefined): string {
		const raw = (cover || '').trim();
		const matched = COVER_OPTIONS.find((opt) => raw.endsWith(opt.file));
		return matched ? matched.path : COVER_OPTIONS[0].path;
	}

	function categoryStyle(cat: string) {
		switch (cat) {
			case 'Rilis Utama':
				return {
					cls: 'border-emerald-500/35 bg-emerald-500/15 text-emerald-300',
					icon: Star
				};
			case 'Fitur Baru':
				return {
					cls: 'border-sky-500/35 bg-sky-500/15 text-sky-300',
					icon: Sparkles
				};
			case 'Peningkatan':
				return {
					cls: 'border-purple-500/35 bg-purple-500/15 text-purple-300',
					icon: TrendingUp
				};
			case 'Perbaikan':
				return {
					cls: 'border-amber-500/35 bg-amber-500/15 text-amber-300',
					icon: Wrench
				};
			case 'Keamanan':
				return {
					cls: 'border-rose-500/40 bg-rose-500/20 text-rose-300',
					icon: Shield
				};
			default:
				return {
					cls: 'border-white/15 bg-white/8 text-[#dac6ce]',
					icon: FileText
				};
		}
	}

	let changelogs = $state<ChangelogRecord[]>([]);
	let loading = $state(true);
	let errorMessage = $state('');

	// Filters & Sort
	let categoryFilter = $state<string>('Semua');
	let statusFilter = $state<'all' | 'published' | 'draft'>('all');
	let searchQuery = $state('');
	let sortBy = $state<'newest' | 'oldest' | 'version'>('newest');
	let currentPage = $state(1);
	const pageSize = 5;

	// Editor State (Right Column)
	let editingId = $state<number | null>(null);
	let version = $state('');
	let title = $state('');
	let category = $state<string>(CHANGELOG_CATEGORIES[0]);
	let releaseDate = $state(todayYmd());
	let status = $state<ChangelogStatus>('published');
	let summary = $state('');
	let contentMarkdown = $state('');
	let coverImage = $state(COVER_OPTIONS[0].path);
	let editorTab = $state<'editor' | 'preview'>('editor');
	let markdownTextarea = $state<HTMLTextAreaElement | null>(null);
	let saving = $state(false);
	let formError = $state('');
	let editorCardEl = $state<HTMLElement | null>(null);

	// Delete Confirm
	let deleteOpen = $state(false);
	let deleteLoading = $state(false);
	let deletingItem = $state<ChangelogRecord | null>(null);

	async function loadChangelogs() {
		loading = true;
		errorMessage = '';
		try {
			changelogs = await adminApi.listAdminChangelogs();
		} catch (err) {
			errorMessage =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat daftar changelog.';
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		loadChangelogs();
	});

	const categoryCounts = $derived.by(() => {
		const counts: Record<string, number> = { Semua: changelogs.length };
		for (const cat of CHANGELOG_CATEGORIES) {
			counts[cat] = 0;
		}
		for (const cl of changelogs) {
			if (counts[cl.category] !== undefined) {
				counts[cl.category] += 1;
			} else {
				counts['Lainnya'] = (counts['Lainnya'] ?? 0) + 1;
			}
		}
		return counts;
	});

	const filteredChangelogs = $derived.by(() => {
		const q = searchQuery.trim().toLowerCase();
		const list = changelogs.filter((cl) => {
			if (categoryFilter !== 'Semua' && cl.category !== categoryFilter) return false;
			if (statusFilter !== 'all' && cl.status !== statusFilter) return false;
			if (q) {
				const haystack = `${cl.version} ${cl.title} ${cl.summary} ${cl.category} ${cl.content_markdown}`.toLowerCase();
				if (!haystack.includes(q)) return false;
			}
			return true;
		});

		return [...list].sort((a, b) => {
			if (sortBy === 'oldest') {
				return (a.release_date || a.created_at).localeCompare(b.release_date || b.created_at);
			}
			if (sortBy === 'version') {
				return b.version.localeCompare(a.version, undefined, { numeric: true, sensitivity: 'base' });
			}
			// newest
			return (b.release_date || b.created_at).localeCompare(a.release_date || a.created_at);
		});
	});

	const paginatedChangelogs = $derived.by(() => {
		const start = (currentPage - 1) * pageSize;
		return filteredChangelogs.slice(start, start + pageSize);
	});

	$effect(() => {
		const maxPage = Math.max(1, Math.ceil(filteredChangelogs.length / pageSize));
		if (currentPage > maxPage) {
			currentPage = maxPage;
		}
	});

	function resetForm() {
		editingId = null;
		version = '';
		title = '';
		category = CHANGELOG_CATEGORIES[0];
		releaseDate = todayYmd();
		status = 'published';
		summary = '';
		contentMarkdown = '';
		coverImage = COVER_OPTIONS[0].path;
		editorTab = 'editor';
		formError = '';
	}

	function startCreate() {
		resetForm();
		editorCardEl?.scrollIntoView({ behavior: 'smooth', block: 'start' });
	}

	function loadIntoEditor(cl: ChangelogRecord) {
		editingId = cl.id;
		version = cl.version;
		title = cl.title;
		category = cl.category || CHANGELOG_CATEGORIES[0];
		releaseDate = cl.release_date || todayYmd();
		status = cl.status === 'draft' ? 'draft' : 'published';
		summary = cl.summary || '';
		contentMarkdown = cl.content_markdown || '';
		coverImage = normalizeCoverChoice(cl.cover_image);
		editorTab = 'editor';
		formError = '';
		editorCardEl?.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
	}

	function duplicateIntoEditor(cl: ChangelogRecord) {
		editingId = null;
		version = `${cl.version}-copy`;
		title = `${cl.title} (Salinan)`;
		category = cl.category || CHANGELOG_CATEGORIES[0];
		releaseDate = todayYmd();
		status = 'draft';
		summary = cl.summary || '';
		contentMarkdown = cl.content_markdown || '';
		coverImage = normalizeCoverChoice(cl.cover_image);
		editorTab = 'editor';
		formError = '';
		toast.info(`Memuat salinan ${cl.version} sebagai draf baru.`);
		editorCardEl?.scrollIntoView({ behavior: 'smooth', block: 'start' });
	}

	function openDelete(cl: ChangelogRecord) {
		deletingItem = cl;
		deleteOpen = true;
	}

	async function handleSave(e: SubmitEvent) {
		e.preventDefault();
		formError = '';

		if (!version.trim() || !title.trim()) {
			formError = 'Versi dan judul changelog wajib diisi.';
			return;
		}

		const payload: ChangelogPayload = {
			version: version.trim(),
			title: title.trim(),
			category: category || CHANGELOG_CATEGORIES[0],
			release_date: releaseDate || todayYmd(),
			status,
			summary: summary.trim(),
			content_markdown: contentMarkdown,
			cover_image: coverImage
		};

		saving = true;
		try {
			if (editingId !== null) {
				await adminApi.updateAdminChangelog(editingId, payload);
				toast.success(`Changelog ${payload.version} berhasil diperbarui.`);
			} else {
				const created = await adminApi.createAdminChangelog(payload);
				toast.success(`Changelog ${created.version} berhasil dibuat.`);
				resetForm();
			}
			await loadChangelogs();
		} catch (err) {
			formError = err instanceof Error ? err.message : 'Gagal menyimpan changelog.';
			toast.error(formError);
		} finally {
			saving = false;
		}
	}

	async function handleDeleteConfirm() {
		if (!deletingItem) return;
		deleteLoading = true;
		try {
			await adminApi.deleteAdminChangelog(deletingItem.id);
			toast.success(`Changelog ${deletingItem.version} telah dihapus.`);
			if (editingId === deletingItem.id) {
				resetForm();
			}
			deleteOpen = false;
			deletingItem = null;
			await loadChangelogs();
		} catch (err) {
			toast.error(err instanceof Error ? err.message : 'Gagal menghapus changelog.');
		} finally {
			deleteLoading = false;
		}
	}

	const selectedCoverOption = $derived(
		COVER_OPTIONS.find((c) => c.path === coverImage) ?? COVER_OPTIONS[0]
	);
</script>

<svelte:head>
	<title>Kelola Changelog — Admin High School DxD API</title>
</svelte:head>

<div class="space-y-5">
	<PageHero
		eyebrow="Admin / Changelog"
		title="Kelola"
		accentTitle="Changelog"
		subtitle="Buat, edit, dan kelola riwayat perubahan (changelog) API."
		image="/images/hero-rias-reach.png"
	>
		{#snippet actions()}
			<Button size="sm" onclick={startCreate}>
				<Plus class="size-4" />
				Buat Changelog
			</Button>
			<Button variant="outline" size="sm" onclick={loadChangelogs} disabled={loading}>
				<RefreshCw class="size-3.5 {loading ? 'animate-spin' : ''}" />
				Refresh
			</Button>
		{/snippet}
	</PageHero>

	<!-- Category Pills + Status Filter + Primary CTA Bar -->
	<div class="flex flex-col gap-3 lg:flex-row lg:items-center lg:justify-between">
		<div class="flex flex-wrap items-center gap-2">
			{#each ['Semua', ...CHANGELOG_CATEGORIES] as cat (cat)}
				{@const active = categoryFilter === cat}
				<button
					type="button"
					onclick={() => {
						categoryFilter = cat;
						currentPage = 1;
					}}
					class="inline-flex cursor-pointer items-center gap-1.5 rounded-xl border px-3 py-1.5 text-xs font-semibold transition-all {active
						? 'dxd-btn-crimson border-[#ff2b5e]/50 text-white'
						: 'border-[#ff2b5e]/22 bg-[#17070e]/90 text-[#d0bac3] hover:border-[#ff2b5e]/55 hover:text-white'}"
				>
					<span>{cat}</span>
					<span
						class="rounded-md px-1.5 py-0.2 text-[10px] font-mono {active
							? 'bg-black/25 text-white'
							: 'bg-white/8 text-[#9b808b]'}"
					>
						{categoryCounts[cat] ?? 0}
					</span>
				</button>
			{/each}
		</div>

		<div class="flex flex-wrap items-center gap-2">
			<Select.NativeSelect
				bind:value={statusFilter}
				onchange={() => (currentPage = 1)}
				class="h-9 w-auto min-w-[145px] text-xs"
				aria-label="Filter Status Publikasi"
			>
				<option value="all">Semua Status</option>
				<option value="published">Published (Publik)</option>
				<option value="draft">Draft (Draf)</option>
			</Select.NativeSelect>
		</div>
	</div>

	<!-- 2-Column Workspace -->
	<div class="grid grid-cols-1 items-start gap-5 xl:grid-cols-[1fr_410px]">
		<!-- Left Column: Search, Sort, Changelog Cards & Pagination -->
		<div class="min-w-0 space-y-4">
			<div class="dxd-card rounded-2xl p-3.5">
				<div class="grid grid-cols-1 gap-2.5 sm:grid-cols-12">
					<div class="sm:col-span-8">
						<SearchInput
							bind:value={searchQuery}
							placeholder="Cari changelog, versi, atau judul..."
							onSubmit={() => (currentPage = 1)}
						/>
					</div>
					<div class="sm:col-span-4">
						<Select.NativeSelect
							bind:value={sortBy}
							onchange={() => (currentPage = 1)}
							aria-label="Urutkan Changelog"
						>
							<option value="newest">Urutkan: Terbaru</option>
							<option value="oldest">Urutkan: Terlama</option>
							<option value="version">Urutkan: Versi</option>
						</Select.NativeSelect>
					</div>
				</div>
			</div>

			{#if loading && changelogs.length === 0}
				<LoadingState variant="table" count={4} />
			{:else if errorMessage && changelogs.length === 0}
				<ErrorState message={errorMessage} onRetry={loadChangelogs} />
			{:else if filteredChangelogs.length === 0}
				<EmptyState
					icon={History}
					title="Belum Ada Changelog"
					description={searchQuery || categoryFilter !== 'Semua' || statusFilter !== 'all'
						? 'Tidak ada changelog yang cocok dengan filter aktif.'
						: 'Buat catatan rilis pertama Anda menggunakan editor di sebelah kanan.'}
				>
					{#snippet action()}
						{#if searchQuery || categoryFilter !== 'Semua' || statusFilter !== 'all'}
							<Button
								variant="outline"
								size="sm"
								onclick={() => {
									searchQuery = '';
									categoryFilter = 'Semua';
									statusFilter = 'all';
									currentPage = 1;
								}}
							>
								Reset Filter
							</Button>
						{/if}
						<Button size="sm" onclick={startCreate}>
							<Plus class="size-4" /> Buat Changelog
						</Button>
					{/snippet}
				</EmptyState>
			{:else}
				<div class="space-y-3">
					{#each paginatedChangelogs as cl (cl.id)}
						{@const isSelected = editingId === cl.id}
						{@const catMeta = categoryStyle(cl.category)}
						{@const CatIcon = catMeta.icon}
						<div
							role="button"
							tabindex="0"
							onclick={() => loadIntoEditor(cl)}
							onkeydown={(e) => {
								if (e.key === 'Enter' || e.key === ' ') {
									e.preventDefault();
									loadIntoEditor(cl);
								}
							}}
							class="dxd-card dxd-card-interactive group cursor-pointer rounded-2xl p-4 outline-none focus-visible:ring-2 focus-visible:ring-[#ff2b5e] {isSelected
								? 'border-[#ff2b5e] shadow-[0_0_24px_rgba(255,43,94,0.22)]'
								: ''}"
						>
							<div class="flex flex-col gap-3.5 sm:flex-row sm:items-center">
								<!-- Cover Thumbnail -->
								<img
									src={resolveAssetUrl(cl.cover_image, '/images/cover-rias.png')}
									alt={cl.title}
									class="h-28 w-full shrink-0 rounded-xl border border-[#ff2b5e]/30 object-cover sm:h-[82px] sm:w-[116px]"
								/>

								<!-- Content -->
								<div class="min-w-0 flex-1 space-y-1.5">
									<div class="flex flex-wrap items-center justify-between gap-2">
										<div class="flex flex-wrap items-center gap-1.5">
											<span
												class="rounded-md border border-[#ff2b5e]/40 bg-[#ff2b5e]/16 px-2 py-0.5 font-mono text-[11px] font-bold text-[#fda4af]"
											>
												{cl.version}
											</span>
											<span
												class="inline-flex items-center gap-1 rounded-full border px-2 py-0.5 text-[11px] font-semibold {catMeta.cls}"
											>
												<CatIcon class="size-3" />
												{cl.category}
											</span>
											<StatusBadge status={cl.status} dot={true} />
										</div>

										<span class="inline-flex items-center gap-1 text-[11px] text-[#9b808b]">
											<Calendar class="size-3" />
											{formatDateId(cl.release_date)}
										</span>
									</div>

									<h3 class="truncate text-sm font-bold text-white sm:text-[15px]">
										{cl.title}
									</h3>

									<p class="line-clamp-2 text-xs leading-relaxed text-[#b99fa9]">
										{cl.summary || 'Tidak ada ringkasan singkat.'}
									</p>

									<!-- Actions Row -->
									<div class="flex flex-wrap items-center justify-between gap-2 pt-1">
										{#if cl.status === 'published'}
											<a
												href="/changelogs/{cl.id}"
												onclick={(e) => e.stopPropagation()}
												class="inline-flex items-center gap-1 text-[11px] font-medium text-[#fda4af] hover:text-white"
											>
												Lihat Halaman Publik
												<ExternalLink class="size-3" />
											</a>
										{:else}
											<span class="text-[11px] text-amber-300/80">Hanya terlihat oleh admin (Draft)</span>
										{/if}

										<div class="flex items-center gap-1.5">
											<button
												type="button"
												title="Edit Changelog"
												aria-label="Edit Changelog"
												onclick={(e) => {
													e.stopPropagation();
													loadIntoEditor(cl);
												}}
												class="inline-flex size-8 cursor-pointer items-center justify-center rounded-lg border border-[#ff2b5e]/25 bg-[#1b0911] text-[#dac6ce] transition-colors hover:border-[#ff2b5e] hover:bg-[#ff2b5e]/15 hover:text-white"
											>
												<Pencil class="size-3.5" />
											</button>
											<button
												type="button"
												title="Duplikat sebagai Draf Baru"
												aria-label="Duplikat Changelog"
												onclick={(e) => {
													e.stopPropagation();
													duplicateIntoEditor(cl);
												}}
												class="inline-flex size-8 cursor-pointer items-center justify-center rounded-lg border border-[#ff2b5e]/25 bg-[#1b0911] text-[#dac6ce] transition-colors hover:border-[#ff2b5e] hover:bg-[#ff2b5e]/15 hover:text-white"
											>
												<Copy class="size-3.5" />
											</button>
											<button
												type="button"
												title="Hapus Changelog"
												aria-label="Hapus Changelog"
												onclick={(e) => {
													e.stopPropagation();
													openDelete(cl);
												}}
												class="inline-flex size-8 cursor-pointer items-center justify-center rounded-lg border border-rose-500/30 bg-rose-500/10 text-rose-300 transition-colors hover:border-rose-500 hover:bg-rose-500/20 hover:text-white"
											>
												<Trash2 class="size-3.5" />
											</button>
										</div>
									</div>
								</div>
							</div>
						</div>
					{/each}
				</div>

				<Pagination
					page={currentPage}
					totalItems={filteredChangelogs.length}
					{pageSize}
					onPageChange={(p) => (currentPage = p)}
				/>
			{/if}
		</div>

		<!-- Right Column: Sticky Buat / Edit Changelog Editor Card -->
		<aside
			bind:this={editorCardEl}
			class="dxd-card min-w-0 rounded-2xl p-4 sm:p-5 xl:sticky xl:top-20"
		>
			<div class="mb-4 flex items-center justify-between gap-2 border-b border-[#ff2b5e]/18 pb-3">
				<div class="flex items-center gap-2 min-w-0">
					<div class="flex size-8 shrink-0 items-center justify-center rounded-lg border border-[#ff2b5e]/35 bg-[#ff2b5e]/15 text-[#ff2b5e]">
						<FileText class="size-4" />
					</div>
					<div class="min-w-0">
						<h2 class="truncate text-sm font-bold text-white">
							{editingId !== null ? `Edit Changelog #${editingId}` : 'Buat Changelog Baru'}
						</h2>
						<p class="text-[11px] text-[#9b808b]">
							{editingId !== null ? 'Perbarui detail rilis terpilih' : 'Publikasikan atau simpan sebagai draf'}
						</p>
					</div>
				</div>
				{#if editingId !== null}
					<Button variant="ghost" size="sm" onclick={resetForm}>
						<Plus class="size-3.5" /> Baru
					</Button>
				{/if}
			</div>

			<form onsubmit={handleSave} class="min-w-0 space-y-3.5">
				{#if formError}
					<div class="rounded-lg border border-rose-500/45 bg-rose-500/15 px-3 py-2 text-xs text-rose-200">
						{formError}
					</div>
				{/if}

				<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
					<div class="min-w-0 space-y-1.5">
						<Label for="cl-version">Versi *</Label>
						<Input
							id="cl-version"
							bind:value={version}
							placeholder="v1.1.0"
							class="font-mono"
							required
						/>
					</div>

					<div class="min-w-0 space-y-1.5">
						<Label for="cl-date">Tanggal Rilis *</Label>
						<Input id="cl-date" type="date" bind:value={releaseDate} required />
					</div>
				</div>

				<div class="min-w-0 space-y-1.5">
					<Label for="cl-title">Judul *</Label>
					<Input
						id="cl-title"
						bind:value={title}
						placeholder="Rilis Stabil Pertama (Stable Release)"
						required
					/>
				</div>

				<div class="grid grid-cols-1 gap-3 sm:grid-cols-2">
					<div class="min-w-0 space-y-1.5">
						<Label for="cl-category">Kategori *</Label>
						<Select.NativeSelect id="cl-category" bind:value={category}>
							{#each CHANGELOG_CATEGORIES as cat (cat)}
								<option value={cat}>{cat}</option>
							{/each}
						</Select.NativeSelect>
					</div>

					<div class="min-w-0 space-y-1.5">
						<Label for="cl-status">Status Publikasi *</Label>
						<Select.NativeSelect id="cl-status" bind:value={status}>
							<option value="published">Publik (published)</option>
							<option value="draft">Draf (draft)</option>
						</Select.NativeSelect>
					</div>
				</div>

				<div class="min-w-0 space-y-1.5">
					<Label for="cl-summary">Ringkasan</Label>
					<Textarea
						id="cl-summary"
						bind:value={summary}
						rows={2}
						placeholder="Ringkasan singkat perubahan pada versi ini..."
					/>
				</div>

				<!-- Markdown Editor + Live Preview Tabs -->
				<div class="min-w-0 space-y-1.5">
					<Label>Konten Perubahan (Markdown)</Label>
					<Tabs.Root bind:value={editorTab}>
						<Tabs.List class="w-full">
							<Tabs.Trigger value="editor" class="flex-1 text-xs">Editor</Tabs.Trigger>
							<Tabs.Trigger value="preview" class="flex-1 text-xs">Preview</Tabs.Trigger>
						</Tabs.List>

						<Tabs.Content value="editor" class="mt-2">
							<MarkdownToolbar bind:value={contentMarkdown} textareaEl={markdownTextarea} />
							<Textarea
								bind:ref={markdownTextarea}
								bind:value={contentMarkdown}
								rows={7}
								class="rounded-t-none font-mono text-xs leading-relaxed"
								placeholder={'## Perubahan\n- Menambahkan endpoint baru\n- Optimasi performa query SQLite'}
							/>
						</Tabs.Content>

						<Tabs.Content value="preview" class="mt-2">
							<div class="max-h-60 min-h-[168px] overflow-y-auto rounded-lg border border-white/12 bg-[#12050a] p-3.5">
								{#if contentMarkdown.trim()}
									<MarkdownView content={contentMarkdown} class="text-xs" />
								{:else}
									<p class="text-xs italic text-[#8f727e]">
										Belum ada konten Markdown untuk dipratinjau.
									</p>
								{/if}
							</div>
						</Tabs.Content>
					</Tabs.Root>
				</div>

				<!-- Cover Image Picker (4 HD Covers) -->
				<div class="min-w-0 space-y-2">
					<Label>Gambar Cover</Label>
					<div class="flex items-center gap-3 rounded-xl border border-white/10 bg-[#12050a]/85 p-2.5">
						<img
							src={resolveAssetUrl(coverImage, '/images/cover-rias.png')}
							alt={selectedCoverOption.label}
							class="h-12 w-20 shrink-0 rounded-lg border border-[#ff2b5e]/40 object-cover"
						/>
						<div class="min-w-0 flex-1">
							<p class="truncate text-xs font-semibold text-white">{selectedCoverOption.label}</p>
							<p class="truncate font-mono text-[10px] text-[#8f727e]">{selectedCoverOption.file}</p>
						</div>
					</div>
					<div class="grid grid-cols-4 gap-2">
						{#each COVER_OPTIONS as opt (opt.path)}
							{@const selected = coverImage === opt.path}
							<button
								type="button"
								onclick={() => (coverImage = opt.path)}
								title={opt.label}
								class="group relative cursor-pointer overflow-hidden rounded-lg border-2 transition-all {selected
									? 'border-[#ff2b5e] shadow-[0_0_12px_rgba(255,43,94,0.45)]'
									: 'border-white/10 opacity-75 hover:border-[#ff2b5e]/50 hover:opacity-100'}"
							>
								<img src={opt.path} alt={opt.label} class="h-11 w-full object-cover" />
							</button>
						{/each}
					</div>
				</div>

				<!-- Footer Buttons -->
				<div class="grid grid-cols-1 gap-2.5 pt-2 sm:grid-cols-2">
					<Button
						type="button"
						variant="outline"
						class="w-full"
						onclick={resetForm}
						disabled={saving}
					>
						<X class="size-4" />
						Batal
					</Button>
					<Button type="submit" class="w-full" disabled={saving}>
						{#if saving}
							<Loader2 class="size-4 animate-spin" />
						{:else}
							<Save class="size-4" />
						{/if}
						Simpan Changelog
					</Button>
				</div>
			</form>
		</aside>
	</div>
</div>

<ConfirmDialog
	bind:open={deleteOpen}
	title="Hapus Changelog?"
	description={deletingItem
		? `Riwayat perubahan ${deletingItem.version} — "${deletingItem.title}" akan dihapus permanen.`
		: ''}
	confirmLabel="Hapus Changelog"
	destructive={true}
	loading={deleteLoading}
	onConfirm={handleDeleteConfirm}
/>
