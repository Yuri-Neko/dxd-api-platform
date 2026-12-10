<script lang="ts">
	import { page } from '$app/state';
	import {
		ArrowLeft,
		Calendar,
		Clock,
		FileText,
		Rss,
		Tag,
		User
	} from 'lucide-svelte';
	import PublicLayout from '$lib/layouts/PublicLayout.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import MarkdownView from '$lib/components/MarkdownView.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import ChangelogCategoryBadge from '$lib/components/user/ChangelogCategoryBadge.svelte';
	import * as Card from '$lib/components/ui/card';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import { ApiError, changelogsApi, resolveAssetUrl } from '$lib/api';
	import { formatDateId, formatDateTimeId } from '$lib/utils/format';
	import type { ChangelogRecord } from '$lib/types/api';

	const changelogId = $derived(page.params.id ?? '');

	let loading = $state(true);
	let loadError = $state<string | null>(null);
	let notFound = $state(false);
	let changelog = $state<ChangelogRecord | null>(null);

	async function loadDetail(id: string) {
		if (!id) {
			notFound = true;
			loadError = 'Parameter changelog tidak valid.';
			loading = false;
			return;
		}
		loading = true;
		loadError = null;
		notFound = false;
		try {
			changelog = await changelogsApi.getChangelog(id);
		} catch (err) {
			changelog = null;
			if (err instanceof ApiError) {
				notFound = err.status === 404;
				loadError = err.message;
			} else {
				loadError = 'Gagal memuat detail changelog dari server.';
			}
		} finally {
			loading = false;
		}
	}

	$effect(() => {
		const id = changelogId;
		loadDetail(id);
	});
</script>

<svelte:head>
	<title>
		{changelog ? `${changelog.version} — ${changelog.title}` : `Detail Changelog #${changelogId}`} — High School DxD Web API
	</title>
</svelte:head>

<PublicLayout>
	<div class="mx-auto max-w-5xl space-y-6 px-4 py-6 sm:px-6 lg:px-8">
		<!-- Breadcrumb -->
		<nav
			class="flex flex-wrap items-center gap-1.5 text-xs text-[#9b808b]"
			aria-label="Breadcrumb"
		>
			<a href="/" class="font-semibold text-[#ff2b5e] hover:underline">Beranda</a>
			<span>/</span>
			<a href="/changelogs" class="font-semibold text-[#ff2b5e] hover:underline">Changelog</a>
			<span>/</span>
			<span class="font-mono text-white">
				{changelog ? changelog.version : `#${changelogId}`}
			</span>
		</nav>

		{#if loading}
			<LoadingState variant="page" />
		{:else if loadError || !changelog}
			<div class="space-y-4">
				<ErrorState
					title={notFound
						? 'Changelog Tidak Ditemukan (404)'
						: 'Gagal Memuat Detail Changelog'}
					message={loadError ??
						'Catatan rilis tidak ditemukan atau masih berstatus draft.'}
					onRetry={notFound ? undefined : () => loadDetail(changelogId)}
				/>
				<div class="flex justify-center">
					<Button href="/changelogs" variant="outline">
						<ArrowLeft class="size-4" />
						<span>Kembali ke Daftar Changelog</span>
					</Button>
				</div>
			</div>
		{:else}
			<!-- Full HD Cover Banner -->
			<section
				class="relative overflow-hidden rounded-2xl border border-[#ff2b5e]/32 bg-[#12040a] shadow-[0_16px_44px_rgba(0,0,0,0.52)]"
			>
				<!-- Cover image -->
				<div class="relative h-52 w-full sm:h-64 md:h-72">
					<img
						src={resolveAssetUrl(changelog.cover_image, '/images/cover-rias.png')}
						alt={changelog.title}
						class="h-full w-full object-cover object-center"
					/>
					<div
						class="absolute inset-0 bg-gradient-to-t from-[#12040a] via-[#12040a]/65 to-[#12040a]/20"
					></div>
					<div
						class="absolute inset-0 bg-gradient-to-r from-[#12040a]/85 via-transparent to-[#12040a]/30"
					></div>

					<!-- Top action buttons inside banner -->
					<div
						class="absolute top-4 right-4 left-4 flex flex-wrap items-center justify-between gap-2"
					>
						<Button href="/changelogs" variant="outline" size="sm">
							<ArrowLeft class="size-3.5" />
							<span>Semua Changelog</span>
						</Button>

						<Button
							href="/api/changelogs/rss"
							target="_blank"
							rel="noopener noreferrer"
							variant="secondary"
							size="sm"
						>
							<Rss class="size-3.5 text-[#ff2b5e]" />
							<span>RSS Feed</span>
						</Button>
					</div>
				</div>

				<!-- Release Header Metadata -->
				<div class="relative -mt-12 space-y-4 px-5 pb-6 sm:px-8 sm:pb-8">
					<div class="flex flex-wrap items-center gap-2">
						<Badge class="font-mono text-xs">
							<Tag class="size-3" />
							{changelog.version}
						</Badge>
						<ChangelogCategoryBadge category={changelog.category} />
						<StatusBadge status={changelog.status} dot />
					</div>

					<h1
						class="text-2xl font-extrabold tracking-tight text-white sm:text-3xl lg:text-4xl"
					>
						{changelog.title}
					</h1>

					{#if changelog.summary}
						<p class="max-w-3xl text-sm leading-relaxed text-[#e2ced6] sm:text-base">
							{changelog.summary}
						</p>
					{/if}

					<div
						class="flex flex-wrap items-center gap-x-5 gap-y-2 border-t border-[#ff2b5e]/16 pt-4 text-xs text-[#9b808b]"
					>
						<span class="inline-flex items-center gap-1.5">
							<Calendar class="size-3.5 text-[#ff2b5e]" />
							<span>
								Tanggal Rilis:
								<strong class="text-[#f3e4ea]">
									{formatDateId(changelog.release_date, { longMonth: true })}
								</strong>
							</span>
						</span>

						<span class="inline-flex items-center gap-1.5">
							<User class="size-3.5 text-[#ff2b5e]" />
							<span>
								Penulis: <strong class="text-[#f3e4ea]">{changelog.created_by}</strong>
							</span>
						</span>

						{#if changelog.updated_at}
							<span class="inline-flex items-center gap-1.5">
								<Clock class="size-3.5 text-[#ff2b5e]" />
								<span>Diperbarui {formatDateTimeId(changelog.updated_at)}</span>
							</span>
						{/if}
					</div>
				</div>
			</section>

			<!-- Full Markdown Content -->
			<Card.Root>
				<Card.Header class="border-b border-[#ff2b5e]/16 pb-4">
					<Card.Title class="flex items-center gap-2 text-base">
						<FileText class="size-4 text-[#ff2b5e]" />
						<span>Detail Catatan Perubahan ({changelog.version})</span>
					</Card.Title>
				</Card.Header>
				<Card.Content class="pt-6">
					{#if changelog.content_markdown.trim()}
						<MarkdownView content={changelog.content_markdown} />
					{:else}
						<p class="text-sm text-[#9b808b]">
							Tidak ada catatan Markdown tambahan untuk rilis ini.
						</p>
					{/if}
				</Card.Content>
				<Card.Footer
					class="flex flex-wrap items-center justify-between gap-3 border-t border-[#ff2b5e]/14 pt-5"
				>
					<Button href="/changelogs" variant="outline" size="sm">
						<ArrowLeft class="size-3.5" />
						<span>Kembali ke Timeline Changelog</span>
					</Button>
					<Button
						href="/api/changelogs/rss"
						target="_blank"
						rel="noopener noreferrer"
						variant="ghost"
						size="sm"
						class="text-[#fda4af]"
					>
						<Rss class="size-3.5 text-[#ff2b5e]" />
						<span>Berlangganan RSS Feed</span>
					</Button>
				</Card.Footer>
			</Card.Root>
		{/if}
	</div>
</PublicLayout>
