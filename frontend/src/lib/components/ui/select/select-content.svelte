<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import { cn } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		sideOffset = 6,
		class: className,
		children,
		...restProps
	}: SelectPrimitive.ContentProps = $props();
</script>

<SelectPrimitive.Portal>
	<SelectPrimitive.Content
		bind:ref
		{sideOffset}
		data-slot="select-content"
		class={cn(
			'z-50 max-h-72 min-w-[var(--bits-select-anchor-width)] overflow-y-auto rounded-xl border border-[#ff2b5e]/35 bg-[#17080f]/98 p-1.5 text-white shadow-[0_18px_40px_rgba(0,0,0,0.72)] backdrop-blur-md outline-none',
			className
		)}
		{...restProps}
	>
		<SelectPrimitive.Viewport class="w-full p-0.5">
			{@render children?.()}
		</SelectPrimitive.Viewport>
	</SelectPrimitive.Content>
</SelectPrimitive.Portal>
