<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	type Props = WithElementRef<HTMLAttributes<HTMLDivElement>, HTMLDivElement> & {
		interactive?: boolean;
	};

	let {
		ref = $bindable(null),
		interactive = false,
		class: className,
		children,
		...restProps
	}: Props = $props();
</script>

<div
	bind:this={ref}
	data-slot="card"
	class={cn(
		'dxd-card flex flex-col rounded-xl text-white',
		interactive && 'dxd-card-interactive',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</div>
