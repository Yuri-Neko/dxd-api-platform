<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	type Props = WithElementRef<HTMLInputAttributes, HTMLInputElement>;

	let {
		ref = $bindable(null),
		value = $bindable(),
		class: className,
		...restProps
	}: Props = $props();
</script>

<input
	bind:this={ref}
	bind:value
	data-slot="input"
	class={cn(
		'flex h-10 w-full min-w-0 rounded-lg border border-white/12 bg-[#160b10]/92 px-3.5 py-2 text-sm text-white placeholder:text-[#7c646e] transition-[border-color,box-shadow] outline-none focus-visible:border-[#ff2b5e] focus-visible:ring-3 focus-visible:ring-[#ff2b5e]/20 disabled:cursor-not-allowed disabled:opacity-50',
		className
	)}
	{...restProps}
/>
