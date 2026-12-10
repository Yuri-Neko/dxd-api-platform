<script lang="ts">
	import type { HTMLTextareaAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	type Props = WithElementRef<HTMLTextareaAttributes, HTMLTextAreaElement>;

	let {
		ref = $bindable(null),
		value = $bindable(),
		class: className,
		...restProps
	}: Props = $props();
</script>

<textarea
	bind:this={ref}
	bind:value
	data-slot="textarea"
	class={cn(
		'flex min-h-24 w-full rounded-lg border border-white/12 bg-[#160b10]/92 px-3.5 py-2.5 text-sm text-white placeholder:text-[#7c646e] transition-[border-color,box-shadow] outline-none focus-visible:border-[#ff2b5e] focus-visible:ring-3 focus-visible:ring-[#ff2b5e]/20 disabled:cursor-not-allowed disabled:opacity-50',
		className
	)}
	{...restProps}
></textarea>
