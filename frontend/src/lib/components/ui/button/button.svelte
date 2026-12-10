<script lang="ts" module>
	import { tv, type VariantProps } from 'tailwind-variants';
	import type { HTMLAnchorAttributes, HTMLButtonAttributes } from 'svelte/elements';

	export const buttonVariants = tv({
		base: 'inline-flex shrink-0 cursor-pointer items-center justify-center gap-2 rounded-lg text-sm font-semibold whitespace-nowrap transition-all outline-none focus-visible:ring-2 focus-visible:ring-[#ff2b5e]/60 disabled:pointer-events-none disabled:opacity-50 [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg:not([class*="size-"])]:size-4',
		variants: {
			variant: {
				default:
					'dxd-btn-crimson border border-[#ff2b5e]/40 text-white hover:brightness-110 active:translate-y-0',
				destructive:
					'bg-rose-700/90 text-white border border-rose-500/50 shadow-sm hover:bg-rose-600',
				outline:
					'border border-[#ff2b5e]/35 bg-[#18090f]/80 text-[#f4e6ec] backdrop-blur-sm hover:border-[#ff2b5e] hover:bg-[#ff2b5e]/14 hover:text-white',
				secondary:
					'border border-white/12 bg-[#210b14] text-[#f3e4ea] hover:border-[#ff2b5e]/45 hover:bg-[#2c0e1b]',
				ghost: 'text-[#d6c0c9] hover:bg-[#ff2b5e]/12 hover:text-white',
				link: 'text-[#ff2b5e] underline-offset-4 hover:underline'
			},
			size: {
				default: 'h-10 px-4 py-2',
				sm: 'h-8 rounded-md px-3 text-xs',
				lg: 'h-11 rounded-xl px-6 text-sm',
				icon: 'size-9 rounded-lg'
			}
		},
		defaultVariants: {
			variant: 'default',
			size: 'default'
		}
	});

	export type ButtonVariant = VariantProps<typeof buttonVariants>['variant'];
	export type ButtonSize = VariantProps<typeof buttonVariants>['size'];

	export type ButtonProps = Omit<HTMLButtonAttributes, 'href'> &
		Omit<HTMLAnchorAttributes, 'type'> & {
			ref?: HTMLElement | null;
			href?: string;
			variant?: ButtonVariant;
			size?: ButtonSize;
		};
</script>

<script lang="ts">
	import { cn } from '$lib/utils/cn';

	let {
		class: className,
		variant = 'default',
		size = 'default',
		ref = $bindable(null),
		href = undefined,
		type = 'button',
		children,
		...restProps
	}: ButtonProps = $props();
</script>

{#if href}
	<a
		bind:this={ref}
		{href}
		data-slot="button"
		class={cn(buttonVariants({ variant, size }), className)}
		{...restProps}
	>
		{@render children?.()}
	</a>
{:else}
	<button
		bind:this={ref}
		{type}
		data-slot="button"
		class={cn(buttonVariants({ variant, size }), className)}
		{...restProps}
	>
		{@render children?.()}
	</button>
{/if}
