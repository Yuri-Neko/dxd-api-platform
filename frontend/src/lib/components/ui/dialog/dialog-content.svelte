<script lang="ts">
	import { Dialog as DialogPrimitive } from 'bits-ui';
	import { X } from 'lucide-svelte';
	import type { Snippet } from 'svelte';
	import { cn, type WithoutChildrenOrChild } from '$lib/utils/cn';
	import DialogOverlay from './dialog-overlay.svelte';

	let {
		ref = $bindable(null),
		class: className,
		showCloseButton = true,
		children,
		...restProps
	}: WithoutChildrenOrChild<DialogPrimitive.ContentProps> & {
		showCloseButton?: boolean;
		children?: Snippet;
	} = $props();
</script>

<DialogPrimitive.Portal>
	<DialogOverlay />
	<DialogPrimitive.Content
		bind:ref
		data-slot="dialog-content"
		class={cn(
			'fixed top-1/2 left-1/2 z-50 grid w-[calc(100%-2rem)] max-w-lg -translate-x-1/2 -translate-y-1/2 gap-4 rounded-2xl border border-[#ff2b5e]/45 bg-[#17080f] p-6 text-white shadow-[0_24px_60px_rgba(0,0,0,0.75),0_0_36px_rgba(255,43,94,0.16)] outline-none max-h-[90vh] overflow-y-auto',
			className
		)}
		{...restProps}
	>
		{@render children?.()}
		{#if showCloseButton}
			<DialogPrimitive.Close
				class="absolute top-4 right-4 inline-flex size-8 cursor-pointer items-center justify-center rounded-lg text-[#9b808b] transition-colors hover:bg-[#ff2b5e]/14 hover:text-white focus-visible:ring-2 focus-visible:ring-[#ff2b5e]/60 outline-none"
				aria-label="Tutup"
			>
				<X class="size-4" />
			</DialogPrimitive.Close>
		{/if}
	</DialogPrimitive.Content>
</DialogPrimitive.Portal>
