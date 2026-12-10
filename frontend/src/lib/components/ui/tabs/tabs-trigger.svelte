<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: TabsPrimitive.TriggerProps = $props();
</script>

<TabsPrimitive.Trigger
	bind:ref
	data-slot="tabs-trigger"
	class={cn(
		'inline-flex flex-1 cursor-pointer items-center justify-center gap-1.5 rounded-lg px-3 py-1.5 text-xs font-semibold whitespace-nowrap text-[#b49aa5] transition-all outline-none hover:text-white focus-visible:ring-2 focus-visible:ring-[#ff2b5e]/50 disabled:pointer-events-none disabled:opacity-50 data-[state=active]:bg-gradient-to-r data-[state=active]:from-[#a6143d] data-[state=active]:to-[#c81242] data-[state=active]:text-white data-[state=active]:shadow-[0_4px_14px_rgba(225,29,72,0.38)]',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</TabsPrimitive.Trigger>
