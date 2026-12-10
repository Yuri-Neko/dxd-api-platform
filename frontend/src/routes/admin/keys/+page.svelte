<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Check,
		Copy,
		Eye,
		EyeOff,
		KeyRound,
		RefreshCw,
		RotateCcw,
		Trash2,
		User
	} from 'lucide-svelte';
	import { adminApi, ApiError } from '$lib/api';
	import type { ApiKeyRecord } from '$lib/types/api';
	import PageHero from '$lib/components/PageHero.svelte';
	import SearchInput from '$lib/components/SearchInput.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Table from '$lib/components/ui/table';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Alert from '$lib/components/ui/alert';
	import { toast } from '$lib/components/ui/sonner';
	import { formatDateTimeId, formatNumberId } from '$lib/utils/format';

	let keys = $state<ApiKeyRecord[]>([]);
	let loading = $state(true);
	let errorMessage = $state('');

	let searchQuery = $state('');
	let currentPage = $state(1);
	const pageSize = 10;

	let revealedMap = $state<Record<number, boolean>>({});
	let copiedId = $state<number | null>(null);

	let resetOpen = $state(false);
	let resetLoading = $state(false);
	let resettingKey = $state<ApiKeyRecord | null>(null);

	let resetResultOpen = $state(false);
	let resetResultValue = $state('');
	let resetResultOwner = $state('');
	let resetResultCopied = $state(false);

	let deleteOpen = $state(false);
	let deleteLoading = $state(false);
	let deletingKey = $state<ApiKeyRecord | null>(null);

	async function loadKeys() {
		loading = true;
		errorMessage = '';
		try {
			keys = await adminApi.listAdminKeys();
		} catch (err) {
			errorMessage =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat daftar API Key.';
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		loadKeys();
	});

	const filteredKeys = $derived.by(() => {
		const q = searchQuery.trim().toLowerCase();
		if (!q) return keys;
		return keys.filter((k) =>
			`${k.id} ${k.user_id} ${k.username} ${k.name} ${k.key_value} ${k.status}`
				.toLowerCase()
				.includes(q)
		);
	});

	const paginatedKeys = $derived.by(() => {
		const start = (currentPage - 1) * pageSize;
		return filteredKeys.slice(start, start + pageSize);
	});

	$effect(() => {
		const maxPage = Math.max(1, Math.ceil(filteredKeys.length / pageSize));
		if (currentPage > maxPage) {
			currentPage = maxPage;
		}
	});

	function maskKey(value: string): string {
		if (!value) return '—';
		if (value.length <= 14) return `${value.slice(0, 4)}••••••••`;
		return `${value.slice(0, 10)}••••••••••${value.slice(-4)}`;
	}

	function toggleReveal(id: number) {
		revealedMap = { ...revealedMap, [id]: !revealedMap[id] };
	}

	async function copyKey(id: number, value: string) {
		try {
			await navigator.clipboard.writeText(value);
			copiedId = id;
			toast.success('API Key disalin ke clipboard.');
			setTimeout(() => {
				if (copiedId === id) copiedId = null;
			}, 1800);
		} catch {
			toast.error('Gagal menyalin API Key.');
		}
	}

	async function copyNewResetKey() {
		try {
			await navigator.clipboard.writeText(resetResultValue);
			resetResultCopied = true;
			toast.success('API Key baru berhasil disalin.');
			setTimeout(() => {
				resetResultCopied = false;
			}, 1800);
		} catch {
			toast.error('Gagal menyalin API Key baru.');
		}
	}

	function openReset(k: ApiKeyRecord) {
		resettingKey = k;
		resetOpen = true;
	}

	function openDelete(k: ApiKeyRecord) {
		deletingKey = k;
		deleteOpen = true;
	}

	async function handleResetConfirm() {
		if (!resettingKey) return;
		resetLoading = true;
		try {
			const res = await adminApi.resetAdminKey(resettingKey.id);
			resetResultValue = res.key_value;
			resetResultOwner = `${resettingKey.name} (@${resettingKey.username})`;
			resetResultCopied = false;
			resetOpen = false;
			resetResultOpen = true;
			toast.success('API Key berhasil direset dengan token baru.');
			await loadKeys();
		} catch (err) {
			toast.error(err instanceof Error ? err.message : 'Gagal mereset API Key.');
		} finally {
			resetLoading = false;
		}
	}

	async function handleDeleteConfirm() {
		if (!deletingKey) return;
		deleteLoading = true;
		try {
			await adminApi.deleteAdminKey(deletingKey.id);
			toast.success(`API Key "${deletingKey.name}" berhasil dicabut.`);
			deleteOpen = false;
			deletingKey = null;
			await loadKeys();
		} catch (err) {
			toast.error(err instanceof Error ? err.message : 'Gagal mencabut API Key.');
		} finally {
			deleteLoading = false;
		}
	}
</script>

<svelte:head>
	<title>Manajemen API Key — Admin High School DxD API</title>
</svelte:head>

<div class="space-y-6">
	<PageHero
		eyebrow="Admin / Autentikasi"
		title="Manajemen"
		accentTitle="API Key"
		subtitle="Pantau seluruh API Key milik developer, total hit penggunaan, serta lakukan reset atau pencabutan token."
		image="/images/hero-rias-reach.png"
	>
		{#snippet actions()}
			<Button variant="outline" size="sm" onclick={loadKeys} disabled={loading}>
				<RefreshCw class="size-3.5 {loading ? 'animate-spin' : ''}" />
				Refresh
			</Button>
		{/snippet}
	</PageHero>

	<!-- Search -->
	<div class="dxd-card rounded-2xl p-4">
		<div class="flex flex-col gap-3 sm:flex-row sm:items-center sm:justify-between">
			<div class="w-full sm:max-w-md">
				<SearchInput
					bind:value={searchQuery}
					placeholder="Cari username, nama key, atau token..."
					onSubmit={() => (currentPage = 1)}
				/>
			</div>
			<p class="text-xs text-[#9b808b]">
				Total terdaftar: <span class="font-bold text-white">{formatNumberId(keys.length)}</span> API Key
			</p>
		</div>
	</div>

	{#if loading && keys.length === 0}
		<LoadingState variant="table" count={5} />
	{:else if errorMessage && keys.length === 0}
		<ErrorState message={errorMessage} onRetry={loadKeys} />
	{:else if filteredKeys.length === 0}
		<EmptyState
			icon={KeyRound}
			title={keys.length === 0 ? 'Belum Ada API Key Terdaftar' : 'API Key Tidak Ditemukan'}
			description={keys.length === 0
				? 'Developer dapat membuat API Key melalui halaman Profil (/profile) dan akan tampil di sini.'
				: 'Coba ubah kata kunci pencarian untuk menemukan API Key yang dicari.'}
		>
			{#snippet action()}
				{#if searchQuery}
					<Button variant="outline" size="sm" onclick={() => (searchQuery = '')}>
						Reset Pencarian
					</Button>
				{/if}
			{/snippet}
		</EmptyState>
	{:else}
		<!-- Mobile Stacked Cards (< md) -->
		<div class="space-y-3 md:hidden">
			{#each paginatedKeys as k (k.id)}
				{@const revealed = Boolean(revealedMap[k.id])}
				<div class="dxd-card rounded-2xl p-4 space-y-3">
					<div class="flex items-start justify-between gap-2">
						<div class="min-w-0">
							<p class="truncate text-sm font-bold text-white">{k.name}</p>
							<p class="inline-flex items-center gap-1 text-xs text-[#9b808b]">
								<User class="size-3" /> @{k.username}
								<span class="font-mono text-[11px] text-[#7c646e]">(UID #{k.user_id})</span>
							</p>
						</div>
						<StatusBadge status={k.status} dot={true} />
					</div>

					<div class="flex items-center gap-1.5 rounded-lg border border-white/10 bg-[#12050a] px-2.5 py-2">
						<code class="min-w-0 flex-1 break-all font-mono text-xs text-[#fda4af]">
							{revealed ? k.key_value : maskKey(k.key_value)}
						</code>
						<button
							type="button"
							onclick={() => toggleReveal(k.id)}
							aria-label={revealed ? 'Sembunyikan key' : 'Tampilkan key'}
							class="inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md text-[#9b808b] hover:bg-white/10 hover:text-white"
						>
							{#if revealed}
								<EyeOff class="size-3.5" />
							{:else}
								<Eye class="size-3.5" />
							{/if}
						</button>
						<button
							type="button"
							onclick={() => copyKey(k.id, k.key_value)}
							aria-label="Salin API Key"
							class="inline-flex size-7 shrink-0 cursor-pointer items-center justify-center rounded-md text-[#9b808b] hover:bg-white/10 hover:text-white"
						>
							{#if copiedId === k.id}
								<Check class="size-3.5 text-emerald-400" />
							{:else}
								<Copy class="size-3.5" />
							{/if}
						</button>
					</div>

					<div class="flex flex-wrap items-center justify-between gap-2 text-[11px] text-[#9b808b]">
						<span>
							Kuota Hari Ini:
							{#if k.is_unlimited}
								<strong class="text-emerald-400">∞ Unlimited</strong>
							{:else}
								<strong class="font-mono text-white">
									{formatNumberId(k.daily_requests_count)} / {formatNumberId(k.daily_limit ?? 1000)}
								</strong>
							{/if}
						</span>
						<span>Total Hits: <strong class="font-mono text-white">{formatNumberId(k.requests_count)}</strong></span>
					</div>

					<div class="flex flex-wrap items-center gap-2 border-t border-white/10 pt-3">
						<Button variant="secondary" size="sm" onclick={() => openReset(k)}>
							<RotateCcw class="size-3.5" /> Reset Key
						</Button>
						<Button
							variant="ghost"
							size="sm"
							class="text-rose-300 hover:bg-rose-500/15 hover:text-rose-200"
							onclick={() => openDelete(k)}
						>
							<Trash2 class="size-3.5" /> Cabut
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
						<Table.Head>Pemilik</Table.Head>
						<Table.Head>Nama Key</Table.Head>
						<Table.Head>Token API Key</Table.Head>
						<Table.Head>Kuota Harian</Table.Head>
						<Table.Head class="text-right">Total Hits</Table.Head>
						<Table.Head>Status</Table.Head>
						<Table.Head>Dibuat / Dipakai</Table.Head>
						<Table.Head class="text-right">Aksi</Table.Head>
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each paginatedKeys as k (k.id)}
						{@const revealed = Boolean(revealedMap[k.id])}
						<Table.Row>
							<Table.Cell>
								<div class="min-w-0">
									<p class="text-xs font-semibold text-white">@{k.username}</p>
									<p class="font-mono text-[11px] text-[#8f727e]">User #{k.user_id}</p>
								</div>
							</Table.Cell>
							<Table.Cell>
								<p class="text-xs font-medium text-white">{k.name}</p>
								<p class="font-mono text-[10px] text-[#8f727e]">Key #{k.id}</p>
							</Table.Cell>
							<Table.Cell>
								<div class="inline-flex max-w-[260px] items-center gap-1.5 rounded-lg border border-white/10 bg-[#12050a] px-2.5 py-1">
									<code class="truncate font-mono text-xs text-[#fda4af]" title={revealed ? k.key_value : 'Tersamar'}>
										{revealed ? k.key_value : maskKey(k.key_value)}
									</code>
									<button
										type="button"
										onclick={() => toggleReveal(k.id)}
										title={revealed ? 'Sembunyikan' : 'Tampilkan'}
										class="inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded text-[#9b808b] hover:bg-white/10 hover:text-white"
									>
										{#if revealed}
											<EyeOff class="size-3.5" />
										{:else}
											<Eye class="size-3.5" />
										{/if}
									</button>
									<button
										type="button"
										onclick={() => copyKey(k.id, k.key_value)}
										title="Salin API Key"
										class="inline-flex size-6 shrink-0 cursor-pointer items-center justify-center rounded text-[#9b808b] hover:bg-white/10 hover:text-white"
									>
										{#if copiedId === k.id}
											<Check class="size-3.5 text-emerald-400" />
										{:else}
											<Copy class="size-3.5" />
										{/if}
									</button>
								</div>
							</Table.Cell>
							<Table.Cell class="whitespace-nowrap">
								{#if k.is_unlimited}
									<span class="inline-flex items-center rounded-full border border-emerald-500/35 bg-emerald-500/12 px-2 py-0.5 text-[11px] font-semibold text-emerald-400">
										∞ Unlimited
									</span>
									<p class="mt-0.5 font-mono text-[10px] text-[#7c646e]">
										Hari ini: {formatNumberId(k.daily_requests_count)}
									</p>
								{:else}
									<p class="font-mono text-xs font-semibold text-white">
										{formatNumberId(k.daily_requests_count)} / {formatNumberId(k.daily_limit ?? 1000)}
									</p>
									<p class="text-[10px] text-[#7c646e]">Reset 00:00 WIB</p>
								{/if}
							</Table.Cell>
							<Table.Cell class="text-right font-mono text-xs font-semibold text-white">
								{formatNumberId(k.requests_count)}
							</Table.Cell>
							<Table.Cell>
								<StatusBadge status={k.status} dot={true} />
							</Table.Cell>
							<Table.Cell class="whitespace-nowrap text-xs text-[#9b808b]">
								<div>{formatDateTimeId(k.created_at)}</div>
								<div class="text-[11px] text-[#7c646e]">
									Dipakai: {k.last_used_at ? formatDateTimeId(k.last_used_at) : 'Belum pernah'}
								</div>
							</Table.Cell>
							<Table.Cell class="text-right">
								<div class="inline-flex items-center justify-end gap-1.5">
									<Button variant="outline" size="sm" onclick={() => openReset(k)}>
										<RotateCcw class="size-3.5" /> Reset
									</Button>
									<Button
										variant="ghost"
										size="sm"
										class="text-rose-300 hover:bg-rose-500/15 hover:text-rose-200"
										onclick={() => openDelete(k)}
									>
										<Trash2 class="size-3.5" /> Cabut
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
			totalItems={filteredKeys.length}
			{pageSize}
			onPageChange={(p) => (currentPage = p)}
		/>
	{/if}
</div>

<!-- Confirm Reset Key -->
<ConfirmDialog
	bind:open={resetOpen}
	title="Reset API Key?"
	description={resettingKey
		? `Token lama untuk "${resettingKey.name}" (@${resettingKey.username}) akan langsung tidak berlaku dan diganti token baru.`
		: ''}
	confirmLabel="Ya, Reset Token"
	destructive={false}
	loading={resetLoading}
	onConfirm={handleResetConfirm}
/>

<!-- Reset Result Dialog -->
<Dialog.Root bind:open={resetResultOpen}>
	<Dialog.Content class="max-w-lg">
		<Dialog.Header>
			<Dialog.Title>Token API Key Baru Dibuat</Dialog.Title>
			<Dialog.Description>
				API Key untuk <strong class="text-white">{resetResultOwner}</strong> telah diperbarui.
			</Dialog.Description>
		</Dialog.Header>
		<Alert.Root variant="success">
			<KeyRound class="size-4" />
			<Alert.Title>Token Baru Aktif</Alert.Title>
			<Alert.Description>
				Berikan token baru ini kepada pemilik akun jika diperlukan. Token lama tidak lagi diterima.
			</Alert.Description>
		</Alert.Root>
		<div class="flex items-center gap-2 rounded-xl border border-[#ff2b5e]/35 bg-[#12050a] p-3">
			<code class="min-w-0 flex-1 break-all font-mono text-xs text-[#fda4af]">
				{resetResultValue}
			</code>
			<Button variant="outline" size="sm" onclick={copyNewResetKey}>
				{#if resetResultCopied}
					<Check class="size-3.5 text-emerald-400" /> Tersalin
				{:else}
					<Copy class="size-3.5" /> Salin
				{/if}
			</Button>
		</div>
		<Dialog.Footer>
			<Button onclick={() => (resetResultOpen = false)}>Selesai</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Confirm Delete Key -->
<ConfirmDialog
	bind:open={deleteOpen}
	title="Cabut & Hapus API Key?"
	description={deletingKey
		? `API Key "${deletingKey.name}" milik @${deletingKey.username} akan dihapus permanen dan tidak bisa digunakan lagi.`
		: ''}
	confirmLabel="Cabut API Key"
	destructive={true}
	loading={deleteLoading}
	onConfirm={handleDeleteConfirm}
/>
