<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import { Check } from 'lucide-svelte';
	import type { Snippet } from 'svelte';
	import { cn, type WithoutChild } from '$lib/utils/cn';

	let {
		ref = $bindable(null),
		class: className,
		value,
		label,
		children: itemChildren,
		...restProps
	}: WithoutChild<SelectPrimitive.ItemProps> & {
		children?: Snippet;
	} = $props();
</script>

<SelectPrimitive.Item
	bind:ref
	{value}
	{label}
	data-slot="select-item"
	class={cn(
		'relative flex w-full cursor-pointer items-center gap-2 rounded-lg py-2 pr-8 pl-2.5 text-sm text-[#e5d4db] outline-none select-none transition-colors data-[highlighted]:bg-[#ff2b5e]/16 data-[highlighted]:text-white data-[disabled]:pointer-events-none data-[disabled]:opacity-50',
		className
	)}
	{...restProps}
>
	{#snippet children({ selected })}
		<span class="truncate">
			{#if itemChildren}
				{@render itemChildren()}
			{:else}
				{label || value}
			{/if}
		</span>
		{#if selected}
			<span class="absolute right-2.5 flex size-4 items-center justify-center text-[#ff2b5e]">
				<Check class="size-3.5" />
			</span>
		{/if}
	{/snippet}
</SelectPrimitive.Item>
