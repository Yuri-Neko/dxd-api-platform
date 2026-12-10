<script lang="ts" module>
	import { tv, type VariantProps } from 'tailwind-variants';

	export const sheetVariants = tv({
		base: 'fixed z-50 flex flex-col bg-[#15060c] text-white shadow-[0_24px_60px_rgba(0,0,0,0.8)] outline-none border-[#ff2b5e]/30',
		variants: {
			side: {
				left: 'inset-y-0 left-0 h-full w-[min(86vw,300px)] border-r',
				right: 'inset-y-0 right-0 h-full w-[min(86vw,320px)] border-l',
				top: 'inset-x-0 top-0 w-full border-b',
				bottom: 'inset-x-0 bottom-0 w-full border-t'
			}
		},
		defaultVariants: {
			side: 'left'
		}
	});

	export type SheetSide = VariantProps<typeof sheetVariants>['side'];
</script>

<script lang="ts">
	import { Dialog as SheetPrimitive } from 'bits-ui';
	import { X } from 'lucide-svelte';
	import type { Snippet } from 'svelte';
	import { cn, type WithoutChildrenOrChild } from '$lib/utils/cn';
	import SheetOverlay from './sheet-overlay.svelte';

	let {
		ref = $bindable(null),
		side = 'left',
		showCloseButton = true,
		class: className,
		children,
		...restProps
	}: WithoutChildrenOrChild<SheetPrimitive.ContentProps> & {
		side?: SheetSide;
		showCloseButton?: boolean;
		children?: Snippet;
	} = $props();
</script>

<SheetPrimitive.Portal>
	<SheetOverlay />
	<SheetPrimitive.Content
		bind:ref
		data-slot="sheet-content"
		class={cn(sheetVariants({ side }), className)}
		{...restProps}
	>
		{@render children?.()}
		{#if showCloseButton}
			<SheetPrimitive.Close
				class="absolute top-3.5 right-3.5 inline-flex size-8 cursor-pointer items-center justify-center rounded-lg text-[#9b808b] transition-colors hover:bg-[#ff2b5e]/15 hover:text-white outline-none"
				aria-label="Tutup panel"
			>
				<X class="size-4" />
			</SheetPrimitive.Close>
		{/if}
	</SheetPrimitive.Content>
</SheetPrimitive.Portal>
