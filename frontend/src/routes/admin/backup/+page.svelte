<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Code2,
		Database,
		Download,
		Eye,
		FileJson,
		HardDriveDownload,
		KeyRound,
		Loader2,
		RefreshCw,
		ShieldCheck,
		Users
	} from 'lucide-svelte';
	import { adminApi, ApiError } from '$lib/api';
	import type { AdminOverview } from '$lib/types/api';
	import PageHero from '$lib/components/PageHero.svelte';
	import StatCard from '$lib/components/StatCard.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import * as Alert from '$lib/components/ui/alert';
	import { toast } from '$lib/components/ui/sonner';
	import { formatBytes, formatDateTimeId, formatNumberId } from '$lib/utils/format';

	interface BackupMetadataPreview {
		exported_at: string;
		service: string;
		size_bytes: number;
		counts: Record<string, number>;
	}

	const EXPORTED_TABLES = [
		{
			key: 'users',
			label: 'users',
			desc: 'Daftar akun pengguna, role, status akun, dan waktu login terakhir (tanpa password hash).'
		},
		{
			key: 'api_keys',
			label: 'api_keys',
			desc: 'Seluruh token API Key milik developer beserta jumlah hits dan status keaktifannya.'
		},
		{
			key: 'endpoints',
			label: 'endpoints',
			desc: 'Katalog endpoint API lengkap termasuk parameter, header, body, dan contoh respons.'
		},
		{
			key: 'docs_articles',
			label: 'docs_articles',
			desc: 'Artikel panduan dokumentasi dan referensi teknis portal developer.'
		},
		{
			key: 'changelogs',
			label: 'changelogs',
			desc: 'Riwayat perubahan versi (baik yang berstatus published maupun draft).'
		},
		{
			key: 'recent_logs',
			label: 'recent_logs',
			desc: 'Catatan log permintaan API terbaru (metode, endpoint, status HTTP, durasi, ukuran).'
		},
		{
			key: 'admin_activities',
			label: 'admin_activities',
			desc: 'Audit jejak aktivitas perubahan yang dilakukan oleh administrator.'
		}
	];

	let overview = $state<AdminOverview | null>(null);
	let loading = $state(true);
	let errorMessage = $state('');

	let previewLoading = $state(false);
	let previewMeta = $state<BackupMetadataPreview | null>(null);

	async function loadOverview() {
		loading = true;
		errorMessage = '';
		try {
			overview = await adminApi.getAdminOverview();
		} catch (err) {
			errorMessage =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat ringkasan data backup.';
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		loadOverview();
	});

	async function inspectBackupMetadata() {
		previewLoading = true;
		try {
			const blob = await adminApi.downloadAdminBackup();
			const text = await blob.text();
			const parsed = JSON.parse(text) as Record<string, unknown>;
			const counts: Record<string, number> = {};
			for (const tbl of EXPORTED_TABLES) {
				const arr = parsed[tbl.key];
				counts[tbl.key] = Array.isArray(arr) ? arr.length : 0;
			}
			previewMeta = {
				exported_at: typeof parsed.exported_at === 'string' ? parsed.exported_at : '',
				service: typeof parsed.service === 'string' ? parsed.service : 'highschool-dxd-api',
				size_bytes: blob.size,
				counts
			};
			toast.success('Metadata snapshot backup berhasil diperiksa.');
		} catch (err) {
			toast.error(err instanceof Error ? err.message : 'Gagal memeriksa metadata backup.');
		} finally {
			previewLoading = false;
		}
	}
</script>

<svelte:head>
	<title>Backup Database — Admin High School DxD API</title>
</svelte:head>

<div class="space-y-6">
	<PageHero
		eyebrow="Admin / Sistem"
		title="Backup"
		accentTitle="Database"
		subtitle="Ekspor snapshot langsung dari database SQLite ke berkas JSON terstruktur untuk arsip dan pemulihan."
		image="/images/hero-akeno.png"
	>
		{#snippet actions()}
			<Button href="/api/admin/backup" download="dxd-api-backup.json" size="sm">
				<Download class="size-4" />
				Unduh Backup JSON
			</Button>
			<Button variant="outline" size="sm" onclick={loadOverview} disabled={loading}>
				<RefreshCw class="size-3.5 {loading ? 'animate-spin' : ''}" />
				Muat Ulang Ringkasan
			</Button>
		{/snippet}
	</PageHero>

	{#if loading && !overview}
		<LoadingState variant="cards" count={4} />
	{:else if errorMessage && !overview}
		<ErrorState message={errorMessage} onRetry={loadOverview} />
	{:else if overview}
		<!-- Real Live Snapshot Record Counts -->
		<section class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4">
			<StatCard
				label="Total User"
				value={formatNumberId(overview.total_users)}
				icon={Users}
				badge="Tercakup"
			/>
			<StatCard
				label="Total Endpoint"
				value={formatNumberId(overview.total_endpoints)}
				icon={Code2}
				badge="Tercakup"
			/>
			<StatCard
				label="API Key Aktif"
				value={formatNumberId(overview.active_api_keys)}
				icon={KeyRound}
				badge="Tercakup"
			/>
			<StatCard
				label="Total Traffic Tercatat"
				value={overview.total_traffic_human}
				icon={Database}
				badge="Live"
			/>
		</section>
	{/if}

	<!-- Main Download & Snapshot Structure -->
	<div class="grid grid-cols-1 gap-5 lg:grid-cols-12">
		<!-- Action Card -->
		<section class="dxd-card flex flex-col justify-between rounded-2xl p-6 lg:col-span-5 space-y-5">
			<div class="space-y-3">
				<div class="flex size-12 items-center justify-center rounded-2xl border border-[#ff2b5e]/35 bg-[#ff2b5e]/14 text-[#ff2b5e]">
					<HardDriveDownload class="size-6" />
				</div>
				<h2 class="text-lg font-extrabold text-white">Ekspor Snapshot SQLite ke JSON</h2>
				<p class="text-xs leading-relaxed text-[#c9b2bc]">
					Endpoint <code class="rounded bg-[#ff2b5e]/15 px-1.5 py-0.5 font-mono text-[#fda4af]">GET /api/admin/backup</code>
					menghasilkan snapshot langsung dari database produksi secara aman tanpa menghentikan layanan API.
				</p>

				<Alert.Root variant="info">
					<ShieldCheck class="size-4" />
					<Alert.Title>Aman & Terautentikasi</Alert.Title>
					<Alert.Description>
						Unduhan hanya dapat diakses oleh sesi administrator aktif dan tidak mengekspor hash kata sandi mentah.
					</Alert.Description>
				</Alert.Root>
			</div>

			<div class="space-y-2.5 pt-2">
				<Button
					href="/api/admin/backup"
					download="dxd-api-backup.json"
					size="lg"
					class="w-full"
				>
					<Download class="size-4" />
					Unduh dxd-api-backup.json
				</Button>

				<Button
					variant="outline"
					class="w-full"
					onclick={inspectBackupMetadata}
					disabled={previewLoading}
				>
					{#if previewLoading}
						<Loader2 class="size-4 animate-spin" />
						Memeriksa Snapshot...
					{:else}
						<Eye class="size-4" />
						Pratinjau Metadata & Jumlah Baris
					{/if}
				</Button>
			</div>

			{#if previewMeta}
				<div class="rounded-xl border border-emerald-500/35 bg-emerald-500/10 p-4 space-y-2 text-xs">
					<div class="flex items-center justify-between gap-2">
						<span class="font-bold text-emerald-300">Snapshot Terverifikasi</span>
						<Badge variant="success">{formatBytes(previewMeta.size_bytes)}</Badge>
					</div>
					<p class="text-[#dac6ce]">
						Service: <strong class="font-mono text-white">{previewMeta.service}</strong>
					</p>
					<p class="text-[#dac6ce]">
						Timestamp: <strong class="font-mono text-white">{formatDateTimeId(previewMeta.exported_at)}</strong>
					</p>
				</div>
			{/if}
		</section>

		<!-- Exported Tables List -->
		<section class="dxd-card rounded-2xl p-6 lg:col-span-7 space-y-4">
			<div class="flex items-center justify-between gap-2 border-b border-[#ff2b5e]/16 pb-3">
				<div class="flex items-center gap-2">
					<FileJson class="size-4 text-[#ff2b5e]" />
					<h2 class="text-sm font-bold text-white">Struktur Tabel yang Diekspor</h2>
				</div>
				<Badge variant="secondary">7 Koleksi JSON</Badge>
			</div>

			<div class="space-y-2.5">
				{#each EXPORTED_TABLES as tbl (tbl.key)}
					<div class="flex flex-col justify-between gap-2 rounded-xl border border-white/8 bg-[#12050a]/80 p-3.5 sm:flex-row sm:items-center">
						<div class="min-w-0 space-y-0.5">
							<p class="font-mono text-xs font-bold text-[#fda4af]">{tbl.label}</p>
							<p class="text-xs text-[#9b808b]">{tbl.desc}</p>
						</div>
						{#if previewMeta}
							<Badge variant="outline" class="shrink-0 font-mono">
								{formatNumberId(previewMeta.counts[tbl.key] ?? 0)} baris
							</Badge>
						{/if}
					</div>
				{/each}
			</div>
		</section>
	</div>
</div>
