<script lang="ts">
	import { Search, X } from 'lucide-svelte';
	import { cn } from '$lib/utils/cn';

	interface Props {
		value: string;
		placeholder?: string;
		shortcutHint?: string;
		inputRef?: HTMLInputElement | null;
		onSubmit?: (value: string) => void;
		class?: string;
	}

	let {
		value = $bindable(''),
		placeholder = 'Cari...',
		shortcutHint,
		inputRef = $bindable(null),
		onSubmit,
		class: className
	}: Props = $props();

	function handleKeydown(e: KeyboardEvent) {
		if (e.key === 'Enter' && onSubmit) {
			onSubmit(value);
		}
	}
</script>

<div class={cn('relative flex items-center w-full', className)}>
	<Search class="pointer-events-none absolute left-3 size-4 text-[#8f727e]" />
	<input
		bind:this={inputRef}
		bind:value
		type="search"
		{placeholder}
		onkeydown={handleKeydown}
		class="h-10 w-full rounded-xl border border-white/12 bg-[#160b10]/92 pr-14 pl-9 text-sm text-white placeholder:text-[#7c646e] transition-[border-color,box-shadow] outline-none focus-visible:border-[#ff2b5e] focus-visible:ring-3 focus-visible:ring-[#ff2b5e]/20"
	/>
	{#if value}
		<button
			type="button"
			onclick={() => {
				value = '';
				onSubmit?.('');
			}}
			aria-label="Hapus pencarian"
			class="absolute right-2.5 inline-flex size-6 cursor-pointer items-center justify-center rounded-md text-[#9b808b] hover:bg-white/10 hover:text-white"
		>
			<X class="size-3.5" />
		</button>
	{:else if shortcutHint}
		<kbd
			class="pointer-events-none absolute right-2.5 hidden rounded-md border border-[#ff2b5e]/25 bg-[#220c15] px-1.5 py-0.5 font-mono text-[10px] font-medium text-[#b99fa9] sm:inline-flex"
		>
			{shortcutHint}
		</kbd>
	{/if}
</div>
