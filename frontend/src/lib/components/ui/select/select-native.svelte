<script lang="ts">
	import type { HTMLSelectAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	type Props = WithElementRef<HTMLSelectAttributes, HTMLSelectElement>;

	let {
		ref = $bindable(null),
		value = $bindable(),
		class: className,
		children,
		...restProps
	}: Props = $props();
</script>

<select
	bind:this={ref}
	bind:value
	data-slot="native-select"
	class={cn(
		'flex h-10 w-full cursor-pointer rounded-lg border border-white/12 bg-[#160b10]/92 px-3 py-2 text-sm text-white transition-[border-color,box-shadow] outline-none focus-visible:border-[#ff2b5e] focus-visible:ring-3 focus-visible:ring-[#ff2b5e]/20 disabled:cursor-not-allowed disabled:opacity-50',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</select>
