<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: WithElementRef<HTMLAttributes<HTMLParagraphElement>, HTMLParagraphElement> = $props();
</script>

<p
	bind:this={ref}
	data-slot="card-description"
	class={cn('text-xs text-[#9b808b]', className)}
	{...restProps}
>
	{@render children?.()}
</p>
