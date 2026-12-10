<script lang="ts">
	import { Check, Copy } from 'lucide-svelte';
	import { toast } from '$lib/components/ui/sonner';
	import { cn } from '$lib/utils/cn';
	import { formatJsonSafe } from '$lib/utils/format';

	interface Props {
		code: string;
		language?: string;
		title?: string;
		prettyJson?: boolean;
		maxHeight?: string;
		class?: string;
	}

	let {
		code,
		language = 'json',
		title,
		prettyJson = false,
		maxHeight = '420px',
		class: className
	}: Props = $props();

	let copied = $state(false);

	const displayCode = $derived(prettyJson ? formatJsonSafe(code) : code);

	async function copyCode() {
		try {
			await navigator.clipboard.writeText(displayCode);
			copied = true;
			toast.success('Berhasil disalin ke clipboard');
			setTimeout(() => {
				copied = false;
			}, 1800);
		} catch {
			toast.error('Gagal menyalin teks');
		}
	}
</script>

<div
	class={cn(
		'overflow-hidden rounded-xl border border-[#ff2b5e]/24 bg-[#0d0408] shadow-inner',
		className
	)}
>
	<div
		class="flex items-center justify-between gap-2 border-b border-[#ff2b5e]/16 bg-[#15060c]/90 px-3.5 py-2"
	>
		<div class="flex items-center gap-2 min-w-0">
			<span class="font-mono text-[11px] font-semibold tracking-wider text-[#fda4af] uppercase">
				{title ?? language}
			</span>
		</div>
		<button
			type="button"
			onclick={copyCode}
			class="inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-white/10 bg-white/5 px-2.5 py-1 text-[11px] font-medium text-[#dac6ce] transition-colors hover:border-[#ff2b5e]/45 hover:bg-[#ff2b5e]/15 hover:text-white"
		>
			{#if copied}
				<Check class="size-3.5 text-emerald-400" />
				<span>Tersalin</span>
			{:else}
				<Copy class="size-3.5" />
				<span>Salin</span>
			{/if}
		</button>
	</div>
	<pre
		style:max-height={maxHeight}
		class="overflow-auto p-3.5 font-mono text-xs leading-relaxed text-[#f3e4ea]"
	><code>{displayCode || '// Tidak ada konten'}</code></pre>
</div>
