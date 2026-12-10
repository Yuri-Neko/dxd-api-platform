<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: WithElementRef<HTMLAttributes<HTMLHeadingElement>, HTMLHeadingElement> = $props();
</script>

<h3
	bind:this={ref}
	data-slot="card-title"
	class={cn('text-base font-bold tracking-tight text-white', className)}
	{...restProps}
>
	{@render children?.()}
</h3>
