<script lang="ts">
	import {
		Check,
		Clock,
		Copy,
		FileCode2,
		HardDrive,
		ListFilter,
		Radio,
		Terminal
	} from 'lucide-svelte';
	import * as Card from '$lib/components/ui/card';
	import * as Tabs from '$lib/components/ui/tabs';
	import * as Table from '$lib/components/ui/table';
	import { Button } from '$lib/components/ui/button';
	import { Badge } from '$lib/components/ui/badge';
	import CodeBlock from '$lib/components/CodeBlock.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import { toast } from '$lib/components/ui/sonner';
	import { formatBytes, formatDateTimeId } from '$lib/utils/format';
	import type { PlaygroundResponseData } from './playgroundTypes';

	interface Props {
		response: PlaygroundResponseData | null;
		loading: boolean;
		error: string | null;
		onRetry?: () => void;
	}

	let { response, loading, error, onRetry }: Props = $props();

	let viewTab = $state<'body' | 'headers'>('body');
	let prettyMode = $state(true);
	let copied = $state(false);

	const detectedLang = $derived.by(() => {
		if (!response) return 'json';
		if (response.isJson) return 'json';
		if (response.contentType.includes('xml') || response.contentType.includes('rss')) return 'xml';
		if (response.contentType.includes('html')) return 'html';
		return 'text';
	});

	async function copyFullResponse() {
		if (!response) return;
		try {
			await navigator.clipboard.writeText(response.bodyText);
			copied = true;
			toast.success('Body respons berhasil disalin.');
			setTimeout(() => {
				copied = false;
			}, 1800);
		} catch {
			toast.error('Gagal menyalin respons.');
		}
	}
</script>

<Card.Root class="flex min-w-0 flex-col">
	<Card.Header class="border-b border-[#ff2b5e]/16 pb-4">
		<div class="flex flex-wrap items-center justify-between gap-2">
			<div>
				<Card.Title class="flex items-center gap-2 text-base">
					<Radio class="size-4 text-[#ff2b5e]" />
					<span>Response Viewer</span>
				</Card.Title>
				<Card.Description>
					Hasil respons HTTP real-time langsung dari server Rust Axum.
				</Card.Description>
			</div>

			{#if response && !loading}
				<Button variant="outline" size="sm" onclick={copyFullResponse}>
					{#if copied}
						<Check class="size-3.5 text-emerald-400" />
						<span>Tersalin</span>
					{:else}
						<Copy class="size-3.5" />
						<span>Salin Respons</span>
					{/if}
				</Button>
			{/if}
		</div>
	</Card.Header>

	<Card.Content class="flex-1 pt-5">
		{#if loading}
			<div class="flex min-h-[300px] flex-col items-center justify-center">
				<LoadingState
					variant="inline"
					label="Mengirim permintaan langsung ke server Rust..."
				/>
			</div>
		{:else if error}
			<ErrorState
				title="Permintaan Jaringan Gagal"
				message={error}
				{onRetry}
				retryLabel="Kirim Ulang"
			/>
		{:else if !response}
			<div
				class="flex min-h-[320px] flex-col items-center justify-center rounded-xl border border-dashed border-[#ff2b5e]/24 bg-[#0d0408]/65 px-6 py-12 text-center"
			>
				<div
					class="mb-4 flex size-14 items-center justify-center rounded-2xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/10 text-[#ff2b5e]"
				>
					<Terminal class="size-7" />
				</div>
				<h3 class="text-sm font-bold text-white sm:text-base">Belum ada respons</h3>
				<p class="mt-1.5 max-w-sm text-xs leading-relaxed text-[#9b808b] sm:text-sm">
					Klik <strong class="text-[#fda4af]">Kirim Request</strong> untuk menguji endpoint
					secara langsung ke server Rust dan melihat status, latensi, header, serta payload
					asli.
				</p>
			</div>
		{:else}
			<div class="space-y-4">
				<!-- Status / Time / Size Bar -->
				<div
					class="flex flex-wrap items-center gap-2 rounded-xl border border-[#ff2b5e]/22 bg-[#11050a]/95 p-3"
				>
					<StatusBadge
						status={response.status}
						label={`${response.status}${response.statusText ? ` ${response.statusText}` : ''}`}
						dot
					/>

					<span
						class="inline-flex items-center gap-1.5 rounded-md border border-white/10 bg-white/5 px-2.5 py-0.5 font-mono text-[11px] text-[#f3e4ea]"
					>
						<Clock class="size-3 text-[#ff2b5e]" />
						{response.durationMs} ms
					</span>

					<span
						class="inline-flex items-center gap-1.5 rounded-md border border-white/10 bg-white/5 px-2.5 py-0.5 font-mono text-[11px] text-[#f3e4ea]"
					>
						<HardDrive class="size-3 text-[#ff2b5e]" />
						{formatBytes(response.sizeBytes)}
					</span>

					{#if response.contentType}
						<Badge variant="secondary" class="max-w-full truncate font-mono text-[10px]">
							{response.contentType.split(';')[0]}
						</Badge>
					{/if}
				</div>

				<p class="break-all font-mono text-[11px] text-[#9b808b]">
					{response.method} {response.finalUrl} · {formatDateTimeId(response.timestamp)}
				</p>

				<!-- Body / Headers Sub-Tabs -->
				<Tabs.Root bind:value={viewTab} class="w-full">
					<div class="flex flex-wrap items-center justify-between gap-2">
						<Tabs.List>
							<Tabs.Trigger value="body">
								<FileCode2 class="size-3.5" />
								<span>Body</span>
							</Tabs.Trigger>
							<Tabs.Trigger value="headers">
								<ListFilter class="size-3.5" />
								<span>Headers</span>
								<span class="rounded-full bg-white/15 px-1.5 py-0.2 text-[10px]">
									{response.headers.length}
								</span>
							</Tabs.Trigger>
						</Tabs.List>

						{#if viewTab === 'body' && response.isJson}
							<div class="inline-flex rounded-lg border border-white/10 bg-[#12050a] p-0.5 text-[11px]">
								<button
									type="button"
									onclick={() => (prettyMode = true)}
									class="cursor-pointer rounded-md px-2.5 py-1 font-medium transition-colors {prettyMode
										? 'bg-[#ff2b5e]/25 text-white'
										: 'text-[#9b808b] hover:text-white'}"
								>
									Pretty
								</button>
								<button
									type="button"
									onclick={() => (prettyMode = false)}
									class="cursor-pointer rounded-md px-2.5 py-1 font-medium transition-colors {!prettyMode
										? 'bg-[#ff2b5e]/25 text-white'
										: 'text-[#9b808b] hover:text-white'}"
								>
									Raw
								</button>
							</div>
						{/if}
					</div>

					<Tabs.Content value="body" class="pt-2">
						<CodeBlock
							code={response.bodyText}
							language={detectedLang}
							title={response.isJson
								? prettyMode
									? 'JSON Response (Formatted)'
									: 'JSON Response (Raw)'
								: `Response (${detectedLang.toUpperCase()})`}
							prettyJson={response.isJson && prettyMode}
							maxHeight="440px"
						/>
					</Tabs.Content>

					<Tabs.Content value="headers" class="pt-2">
						{#if response.headers.length === 0}
							<div
								class="rounded-xl border border-dashed border-[#ff2b5e]/20 p-6 text-center text-xs text-[#9b808b]"
							>
								Tidak ada header respons yang dapat dibaca.
							</div>
						{:else}
							<div class="overflow-hidden rounded-xl border border-[#ff2b5e]/20 bg-[#0d0408]">
								<Table.Root>
									<Table.Header>
										<Table.Row>
											<Table.Head class="w-[38%]">Header</Table.Head>
											<Table.Head>Nilai</Table.Head>
										</Table.Row>
									</Table.Header>
									<Table.Body>
										{#each response.headers as h (h.key)}
											<Table.Row>
												<Table.Cell class="font-mono text-xs font-semibold text-[#fda4af]">
													{h.key}
												</Table.Cell>
												<Table.Cell class="break-all font-mono text-xs text-[#f3e4ea]">
													{h.value}
												</Table.Cell>
											</Table.Row>
										{/each}
									</Table.Body>
								</Table.Root>
							</div>
						{/if}
					</Tabs.Content>
				</Tabs.Root>
			</div>
		{/if}
	</Card.Content>
</Card.Root>
