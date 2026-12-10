<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		sideOffset = 6,
		class: className,
		children,
		...restProps
	}: DropdownMenuPrimitive.ContentProps = $props();
</script>

<DropdownMenuPrimitive.Portal>
	<DropdownMenuPrimitive.Content
		bind:ref
		{sideOffset}
		data-slot="dropdown-menu-content"
		class={cn(
			'z-50 min-w-48 overflow-hidden rounded-xl border border-[#ff2b5e]/35 bg-[#17080f]/98 p-1.5 text-white shadow-[0_18px_40px_rgba(0,0,0,0.7)] backdrop-blur-md outline-none',
			className
		)}
		{...restProps}
	>
		{@render children?.()}
	</DropdownMenuPrimitive.Content>
</DropdownMenuPrimitive.Portal>
