<script lang="ts">
	import { AlertTriangle, RotateCcw } from 'lucide-svelte';
	import { Button } from '$lib/components/ui/button';
	import { cn } from '$lib/utils/cn';

	interface Props {
		title?: string;
		message: string;
		onRetry?: () => void;
		retryLabel?: string;
		class?: string;
	}

	let {
		title = 'Gagal Memuat Data',
		message,
		onRetry,
		retryLabel = 'Coba Lagi',
		class: className
	}: Props = $props();
</script>

<div
	role="alert"
	class={cn(
		'flex flex-col items-center justify-center rounded-2xl border border-[#ff2b5e]/40 bg-[#1a070f]/92 px-6 py-10 text-center',
		className
	)}
>
	<div
		class="mb-3.5 flex size-12 items-center justify-center rounded-xl border border-[#ff2b5e]/40 bg-[#ff2b5e]/15 text-[#ff2b5e]"
	>
		<AlertTriangle class="size-6" />
	</div>
	<h3 class="text-base font-bold text-white">{title}</h3>
	<p class="mt-1.5 max-w-md text-sm text-rose-200/85">{message}</p>
	{#if onRetry}
		<Button variant="outline" size="sm" class="mt-5" onclick={onRetry}>
			<RotateCcw class="size-3.5" />
			{retryLabel}
		</Button>
	{/if}
</div>
