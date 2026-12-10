<script lang="ts" module>
	import { tv, type VariantProps } from 'tailwind-variants';

	export const badgeVariants = tv({
		base: 'inline-flex w-fit shrink-0 items-center justify-center gap-1 rounded-full border px-2.5 py-0.5 text-[11px] font-semibold whitespace-nowrap transition-colors [&>svg]:size-3 [&>svg]:pointer-events-none',
		variants: {
			variant: {
				default: 'border-[#ff2b5e]/40 bg-[#ff2b5e]/16 text-[#fda4af]',
				secondary: 'border-white/12 bg-[#220c15] text-[#dac6ce]',
				destructive: 'border-rose-500/45 bg-rose-500/20 text-rose-300',
				outline: 'border-[#ff2b5e]/30 bg-transparent text-[#f3e4ea]',
				success: 'border-emerald-500/35 bg-emerald-500/15 text-emerald-400',
				warning: 'border-amber-500/35 bg-amber-500/15 text-amber-300',
				info: 'border-sky-500/35 bg-sky-500/15 text-sky-300'
			}
		},
		defaultVariants: {
			variant: 'default'
		}
	});

	export type BadgeVariant = VariantProps<typeof badgeVariants>['variant'];
</script>

<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	type Props = WithElementRef<HTMLAttributes<HTMLSpanElement>, HTMLSpanElement> & {
		variant?: BadgeVariant;
	};

	let {
		ref = $bindable(null),
		variant = 'default',
		class: className,
		children,
		...restProps
	}: Props = $props();
</script>

<span
	bind:this={ref}
	data-slot="badge"
	class={cn(badgeVariants({ variant }), className)}
	{...restProps}
>
	{@render children?.()}
</span>
