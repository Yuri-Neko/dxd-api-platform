<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import { ChevronDown } from 'lucide-svelte';
	import { cn, type WithoutChild } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: WithoutChild<SelectPrimitive.TriggerProps> = $props();
</script>

<SelectPrimitive.Trigger
	bind:ref
	data-slot="select-trigger"
	class={cn(
		'flex h-10 w-full cursor-pointer items-center justify-between gap-2 rounded-lg border border-white/12 bg-[#160b10]/92 px-3.5 py-2 text-sm text-white transition-[border-color,box-shadow] outline-none focus-visible:border-[#ff2b5e] focus-visible:ring-3 focus-visible:ring-[#ff2b5e]/20 disabled:cursor-not-allowed disabled:opacity-50 [&>span]:line-clamp-1',
		className
	)}
	{...restProps}
>
	{@render children?.()}
	<ChevronDown class="size-4 shrink-0 text-[#9b808b]" />
</SelectPrimitive.Trigger>
