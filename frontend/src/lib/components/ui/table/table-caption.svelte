<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: WithElementRef<HTMLAttributes<HTMLElement>, HTMLElement> = $props();
</script>

<caption
	bind:this={ref}
	data-slot="table-caption"
	class={cn('mt-3 text-xs text-[#9b808b]', className)}
	{...restProps}
>
	{@render children?.()}
</caption>
