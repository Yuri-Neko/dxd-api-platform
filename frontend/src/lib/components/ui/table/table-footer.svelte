<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: WithElementRef<HTMLAttributes<HTMLTableSectionElement>, HTMLTableSectionElement> = $props();
</script>

<tfoot
	bind:this={ref}
	data-slot="table-footer"
	class={cn('border-t border-[#ff2b5e]/20 bg-[#1b0a11]/60 font-medium', className)}
	{...restProps}
>
	{@render children?.()}
</tfoot>
