<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: TabsPrimitive.ListProps = $props();
</script>

<TabsPrimitive.List
	bind:ref
	data-slot="tabs-list"
	class={cn(
		'inline-flex h-10 w-fit items-center justify-center rounded-xl border border-[#ff2b5e]/22 bg-[#0f0509]/95 p-1 text-[#b49aa5]',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</TabsPrimitive.List>
