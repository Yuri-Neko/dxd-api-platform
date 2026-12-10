<script lang="ts">
	import { onMount } from 'svelte';
	import {
		Activity,
		ArrowRight,
		BarChart3,
		Clock,
		Code2,
		Database,
		FileText,
		HardDrive,
		KeyRound,
		Pencil,
		RefreshCw,
		Server,
		ShieldCheck,
		User,
		Users,
		Zap
	} from 'lucide-svelte';
	import { adminApi, ApiError, resolveAssetUrl } from '$lib/api';
	import type { AdminOverview } from '$lib/types/api';
	import PageHero from '$lib/components/PageHero.svelte';
	import StatCard from '$lib/components/StatCard.svelte';
	import MethodBadge from '$lib/components/MethodBadge.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import RequestLineChart from '$lib/components/admin/RequestLineChart.svelte';
	import StatusDonutChart from '$lib/components/admin/StatusDonutChart.svelte';
	import HardwareBars from '$lib/components/admin/HardwareBars.svelte';
	import { Button } from '$lib/components/ui/button';
	import * as Table from '$lib/components/ui/table';
	import { Separator } from '$lib/components/ui/separator';
	import { toast } from '$lib/components/ui/sonner';
	import { formatDateTimeId, formatNumberId, relativeTimeId } from '$lib/utils/format';

	let overview = $state<AdminOverview | null>(null);
	let loading = $state(true);
	let refreshing = $state(false);
	let errorMessage = $state('');

	async function loadOverview(isManualRefresh = false) {
		if (isManualRefresh) {
			refreshing = true;
		} else {
			loading = true;
		}
		errorMessage = '';
		try {
			overview = await adminApi.getAdminOverview();
			if (isManualRefresh) {
				toast.success('Ringkasan dashboard berhasil diperbarui.');
			}
		} catch (err) {
			const msg =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat ringkasan admin.';
			errorMessage = msg;
			if (isManualRefresh) {
				toast.error(msg);
			}
		} finally {
			loading = false;
			refreshing = false;
		}
	}

	onMount(() => {
		loadOverview(false);
	});

	function getActivityIcon(iconType: string) {
		const t = (iconType || '').toLowerCase();
		if (t.includes('user')) return Users;
		if (t.includes('key')) return KeyRound;
		if (t.includes('doc') || t.includes('changelog')) return FileText;
		if (t.includes('edit') || t.includes('endpoint')) return Pencil;
		return Zap;
	}

	const serviceStatuses = [
		{ name: 'API Server', icon: Server },
		{ name: 'Database SQLite', icon: Database },
		{ name: 'Session Store', icon: ShieldCheck },
		{ name: 'Storage', icon: HardDrive }
	];
</script>

<svelte:head>
	<title>Admin Dashboard — High School DxD Web API</title>
</svelte:head>

<div class="space-y-6">
	<PageHero
		eyebrow="Admin Panel"
		title="High School"
		accentTitle="DxD Web API Docs"
		subtitle="Kelola pengguna, endpoint, dokumentasi, dan aktivitas API."
		image="/images/admin-hero-rias.png"
		imageAlt="Rias Gremory Admin Panel"
	>
		{#snippet actions()}
			<Button
				variant="outline"
				size="sm"
				onclick={() => loadOverview(true)}
				disabled={loading || refreshing}
			>
				<RefreshCw class="size-3.5 {refreshing ? 'animate-spin' : ''}" />
				{refreshing ? 'Memuat Ulang...' : 'Perbarui Data'}
			</Button>
			<Button href="/admin/monitoring" variant="secondary" size="sm">
				<Activity class="size-3.5 text-emerald-400" />
				Live Monitoring
			</Button>
		{/snippet}
	</PageHero>

	{#if loading && !overview}
		<LoadingState variant="page" />
	{:else if errorMessage && !overview}
		<ErrorState
			title="Gagal Memuat Dashboard Admin"
			message={errorMessage}
			onRetry={() => loadOverview(false)}
		/>
	{:else if overview}
		<!-- 4 Neon KPI Cards -->
		<section class="grid grid-cols-1 gap-4 sm:grid-cols-2 xl:grid-cols-4" aria-label="Ringkasan Metrik">
			<StatCard
				label="Total User"
				value={formatNumberId(overview.total_users)}
				icon={Users}
				href="/admin/users"
				badge="Terdaftar"
			/>
			<StatCard
				label="Total Endpoint"
				value={formatNumberId(overview.total_endpoints)}
				icon={Code2}
				href="/admin/endpoints"
				badge="Katalog"
			/>
			<StatCard
				label="API Key Aktif"
				value={formatNumberId(overview.active_api_keys)}
				icon={KeyRound}
				href="/admin/keys"
				badge="Aktif"
			/>
			<StatCard
				label="Total Traffic"
				value={overview.total_traffic_human}
				icon={Database}
				href="/admin/logs"
				badge="Real-time"
			/>
		</section>

		<!-- Middle 3-Column Analytics Grid -->
		<section class="grid grid-cols-1 gap-4 xl:grid-cols-[1.45fr_1fr_0.95fr]">
			<!-- Request API (7 Hari Terakhir) -->
			<div class="dxd-card flex min-w-0 flex-col rounded-2xl p-5">
				<div class="mb-3 flex flex-wrap items-center justify-between gap-2">
					<div class="flex items-center gap-2">
						<BarChart3 class="size-4 text-[#ff2b5e]" />
						<h2 class="text-sm font-bold text-white">
							Request API <span class="font-normal text-[#9b808b]">(7 Hari Terakhir)</span>
						</h2>
					</div>
				</div>
				<div class="flex-1">
					<RequestLineChart points={overview.daily_requests} />
				</div>
			</div>

			<!-- Status Response Donut -->
			<div class="dxd-card flex min-w-0 flex-col rounded-2xl p-5">
				<div class="mb-4 flex items-center justify-between gap-2">
					<div class="flex items-center gap-2">
						<Activity class="size-4 text-[#ff2b5e]" />
						<h2 class="text-sm font-bold text-white">Status Response</h2>
					</div>
				</div>
				<div class="flex flex-1 items-center">
					<div class="w-full">
						<StatusDonutChart breakdown={overview.status_breakdown} />
					</div>
				</div>
			</div>

			<!-- Status Server + Live Hardware Bars -->
			<div class="dxd-card flex min-w-0 flex-col rounded-2xl p-5">
				<div class="mb-3.5 flex items-center justify-between gap-2">
					<div class="flex items-center gap-2">
						<Server class="size-4 text-[#ff2b5e]" />
						<h2 class="text-sm font-bold text-white">Status Server</h2>
					</div>
					<a
						href="/admin/monitoring"
						class="inline-flex items-center gap-1 text-xs font-semibold text-[#ff2b5e] transition-colors hover:text-[#fda4af]"
					>
						Monitoring
						<ArrowRight class="size-3.5" />
					</a>
				</div>

				<div class="space-y-2.5">
					{#each serviceStatuses as svc (svc.name)}
						{@const SvcIcon = svc.icon}
						<div class="flex items-center justify-between gap-2 text-xs">
							<div class="flex min-w-0 items-center gap-2 text-[#dac6ce]">
								<SvcIcon class="size-3.5 shrink-0 text-[#9b808b]" />
								<span class="truncate">{svc.name}</span>
							</div>
							<StatusBadge status="online" dot={true} />
						</div>
					{/each}
				</div>

				<Separator class="my-4" />

				<div class="mt-auto">
					<HardwareBars usage={overview.server_usage} />
				</div>
			</div>
		</section>

		<!-- Bottom 2-Column Activity Grid -->
		<section class="grid grid-cols-1 gap-4 xl:grid-cols-[1.6fr_1fr]">
			<!-- Request Terbaru -->
			<div class="dxd-card flex min-w-0 flex-col rounded-2xl p-5">
				<div class="mb-4 flex items-center justify-between gap-2">
					<div class="flex items-center gap-2">
						<BarChart3 class="size-4 text-[#ff2b5e]" />
						<h2 class="text-sm font-bold text-white">Request Terbaru</h2>
					</div>
					<a
						href="/admin/logs"
						class="inline-flex items-center gap-1 text-xs font-semibold text-[#ff2b5e] transition-colors hover:text-[#fda4af]"
					>
						Lihat Semua
						<ArrowRight class="size-3.5" />
					</a>
				</div>

				{#if overview.recent_requests.length === 0}
					<EmptyState
						icon={Activity}
						title="Belum Ada Request API"
						description="Permintaan API yang masuk ke server akan tampil secara otomatis di sini."
						class="border-none bg-transparent py-8 shadow-none"
					/>
				{:else}
					<!-- Mobile stacked cards -->
					<div class="space-y-2.5 sm:hidden">
						{#each overview.recent_requests as req (req.id)}
							<div class="rounded-xl border border-white/10 bg-[#18070f]/80 p-3 space-y-2">
								<div class="flex items-center justify-between gap-2">
									<div class="flex items-center gap-2 min-w-0">
										<MethodBadge method={req.method} />
										<StatusBadge status={req.status_code} />
									</div>
									<span class="font-mono text-[11px] text-[#9b808b]">{req.duration_ms} ms</span>
								</div>
								<p class="truncate font-mono text-xs text-white" title={req.endpoint}>
									{req.endpoint}
								</p>
								<div class="flex items-center justify-between gap-2 text-[11px] text-[#9b808b]">
									<span class="inline-flex items-center gap-1 truncate">
										<User class="size-3 shrink-0" />
										{req.username}
									</span>
									<span class="shrink-0">{formatDateTimeId(req.timestamp)}</span>
								</div>
							</div>
						{/each}
					</div>

					<!-- Desktop Table -->
					<div class="hidden sm:block">
						<Table.Root>
							<Table.Header>
								<Table.Row>
									<Table.Head>Waktu</Table.Head>
									<Table.Head>Metode</Table.Head>
									<Table.Head>Endpoint</Table.Head>
									<Table.Head>User</Table.Head>
									<Table.Head>Status</Table.Head>
									<Table.Head class="text-right">Durasi</Table.Head>
								</Table.Row>
							</Table.Header>
							<Table.Body>
								{#each overview.recent_requests as req (req.id)}
									<Table.Row>
										<Table.Cell class="whitespace-nowrap text-xs text-[#9b808b]">
											{formatDateTimeId(req.timestamp)}
										</Table.Cell>
										<Table.Cell>
											<MethodBadge method={req.method} />
										</Table.Cell>
										<Table.Cell class="max-w-[220px] truncate font-mono text-xs text-white" title={req.endpoint}>
											{req.endpoint}
										</Table.Cell>
										<Table.Cell class="whitespace-nowrap text-xs text-[#dac6ce]">
											<span class="inline-flex items-center gap-1.5">
												<User class="size-3.5 text-[#9b808b]" />
												{req.username}
											</span>
										</Table.Cell>
										<Table.Cell>
											<StatusBadge status={req.status_code} />
										</Table.Cell>
										<Table.Cell class="whitespace-nowrap text-right font-mono text-xs text-[#9b808b]">
											{req.duration_ms} ms
										</Table.Cell>
									</Table.Row>
								{/each}
							</Table.Body>
						</Table.Root>
					</div>
				{/if}
			</div>

			<!-- Aktivitas Admin -->
			<div class="dxd-card relative flex min-h-[270px] min-w-0 flex-col overflow-hidden rounded-2xl p-5">
				<div class="relative z-10 mb-4 flex items-center justify-between gap-2">
					<div class="flex items-center gap-2">
						<Clock class="size-4 text-[#ff2b5e]" />
						<h2 class="text-sm font-bold text-white">Aktivitas Admin</h2>
					</div>
				</div>

				{#if overview.admin_activities.length === 0}
					<div class="relative z-10 flex flex-1 items-center xl:pr-28">
						<EmptyState
							icon={Clock}
							title="Belum Ada Aktivitas Admin"
							description="Aksi perubahan user, endpoint, API Key, dan changelog akan tercatat di sini."
							class="w-full border-none bg-transparent py-6 shadow-none"
						/>
					</div>
				{:else}
					<div class="relative z-10 flex-1 space-y-3.5 xl:pr-32">
						{#each overview.admin_activities as act (act.id)}
							{@const ActIcon = getActivityIcon(act.icon_type)}
							<div class="flex items-start gap-3">
								<div
									class="mt-0.5 flex size-8 shrink-0 items-center justify-center rounded-lg border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e]"
								>
									<ActIcon class="size-3.5" />
								</div>
								<div class="min-w-0 flex-1">
									<p class="break-words text-xs leading-relaxed text-[#f3e4ea]">
										<span class="font-semibold text-white">{act.actor}</span>
										<span class="text-[#9b808b]"> • </span>
										{act.action}
									</p>
									<p class="mt-0.5 text-[11px] text-[#8f727e]" title={formatDateTimeId(act.created_at)}>
										{relativeTimeId(act.created_at)}
									</p>
								</div>
							</div>
						{/each}
					</div>
				{/if}

				<!-- Decorative Akeno Artwork on XL screens only, never overlapping text -->
				<img
					src={resolveAssetUrl('/images/akeno-admin.png')}
					alt=""
					aria-hidden="true"
					class="pointer-events-none absolute right-0 bottom-0 z-0 hidden max-h-[215px] w-auto object-contain opacity-90 select-none xl:block"
				/>
			</div>
		</section>
	{/if}
</div>
