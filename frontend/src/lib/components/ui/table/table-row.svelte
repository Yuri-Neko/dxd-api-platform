<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: WithElementRef<HTMLAttributes<HTMLTableRowElement>, HTMLTableRowElement> = $props();
</script>

<tr
	bind:this={ref}
	data-slot="table-row"
	class={cn(
		'border-b border-white/6 transition-colors hover:bg-[#ff2b5e]/6 data-[state=selected]:bg-[#ff2b5e]/12',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</tr>
