<script lang="ts">
	import type { HTMLThAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: WithElementRef<HTMLThAttributes, HTMLTableCellElement> = $props();
</script>

<th
	bind:this={ref}
	data-slot="table-head"
	class={cn(
		'h-10 px-3 text-left align-middle text-[11px] font-semibold tracking-wider text-[#9b808b] uppercase whitespace-nowrap',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</th>
