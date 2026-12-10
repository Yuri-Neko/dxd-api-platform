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

<h5
	bind:this={ref}
	data-slot="alert-title"
	class={cn('mb-1 font-semibold leading-tight tracking-tight', className)}
	{...restProps}
>
	{@render children?.()}
</h5>
