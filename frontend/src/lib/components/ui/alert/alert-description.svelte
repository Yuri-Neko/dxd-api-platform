<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: WithElementRef<HTMLAttributes<HTMLDivElement>, HTMLDivElement> = $props();
</script>

<div
	bind:this={ref}
	data-slot="alert-description"
	class={cn('text-xs leading-relaxed opacity-90 [&_p]:leading-relaxed', className)}
	{...restProps}
>
	{@render children?.()}
</div>
