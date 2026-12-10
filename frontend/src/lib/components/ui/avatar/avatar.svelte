<script lang="ts">
	import { Avatar as AvatarPrimitive } from 'bits-ui';
	import { cn } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		children,
		...restProps
	}: AvatarPrimitive.RootProps = $props();
</script>

<AvatarPrimitive.Root
	bind:ref
	data-slot="avatar"
	class={cn(
		'relative flex size-9 shrink-0 overflow-hidden rounded-full border border-[#ff2b5e]/40 bg-[#210b14]',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</AvatarPrimitive.Root>
