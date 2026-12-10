<script lang="ts">
	import type { HTMLLabelAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	type Props = WithElementRef<HTMLLabelAttributes, HTMLLabelElement>;

	let { ref = $bindable(null), class: className, children, ...restProps }: Props = $props();
</script>

<label
	bind:this={ref}
	data-slot="label"
	class={cn(
		'inline-flex items-center gap-1.5 text-xs font-semibold text-[#dac6ce] select-none peer-disabled:cursor-not-allowed peer-disabled:opacity-60',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</label>
