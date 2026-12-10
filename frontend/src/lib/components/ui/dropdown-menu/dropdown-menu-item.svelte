<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		inset = false,
		variant = 'default',
		class: className,
		children,
		...restProps
	}: DropdownMenuPrimitive.ItemProps & {
		inset?: boolean;
		variant?: 'default' | 'destructive';
	} = $props();
</script>

<DropdownMenuPrimitive.Item
	bind:ref
	data-slot="dropdown-menu-item"
	data-variant={variant}
	class={cn(
		'relative flex cursor-pointer items-center gap-2 rounded-lg px-2.5 py-2 text-sm text-[#e5d4db] outline-none select-none transition-colors data-[highlighted]:bg-[#ff2b5e]/16 data-[highlighted]:text-white data-[disabled]:pointer-events-none data-[disabled]:opacity-50 [&_svg]:size-4 [&_svg]:shrink-0',
		inset && 'pl-8',
		variant === 'destructive' &&
			'text-rose-300 data-[highlighted]:bg-rose-600/20 data-[highlighted]:text-rose-200',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</DropdownMenuPrimitive.Item>
