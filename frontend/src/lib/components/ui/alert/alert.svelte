<script lang="ts" module>
	import { tv, type VariantProps } from 'tailwind-variants';

	export const alertVariants = tv({
		base: 'relative flex w-full items-start gap-3 rounded-xl border px-4 py-3 text-sm leading-relaxed [&>svg]:mt-0.5 [&>svg]:size-4 [&>svg]:shrink-0',
		variants: {
			variant: {
				default: 'border-[#ff2b5e]/30 bg-[#1a0a12]/90 text-[#f3e4ea] [&>svg]:text-[#ff2b5e]',
				destructive: 'border-[#ff2b5e]/55 bg-rose-950/55 text-rose-200 [&>svg]:text-rose-400',
				warning: 'border-amber-500/45 bg-amber-950/35 text-amber-200 [&>svg]:text-amber-400',
				success: 'border-emerald-500/40 bg-emerald-950/35 text-emerald-200 [&>svg]:text-emerald-400',
				info: 'border-sky-500/40 bg-sky-950/35 text-sky-200 [&>svg]:text-sky-400'
			}
		},
		defaultVariants: {
			variant: 'default'
		}
	});

	export type AlertVariant = VariantProps<typeof alertVariants>['variant'];
</script>

<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '$lib/utils/cn';

	type Props = WithElementRef<HTMLAttributes<HTMLDivElement>, HTMLDivElement> & {
		variant?: AlertVariant;
	};

	let {
		ref = $bindable(null),
		variant = 'default',
		class: className,
		children,
		...restProps
	}: Props = $props();
</script>

<div
	bind:this={ref}
	role="alert"
	data-slot="alert"
	class={cn(alertVariants({ variant }), className)}
	{...restProps}
>
	{@render children?.()}
</div>
