<script lang="ts">
	import { Loader2 } from 'lucide-svelte';
	import { Skeleton } from '$lib/components/ui/skeleton';
	import { cn } from '$lib/utils/cn';

	interface Props {
		variant?: 'cards' | 'table' | 'page' | 'inline';
		count?: number;
		label?: string;
		class?: string;
	}

	let {
		variant = 'page',
		count = 4,
		label = 'Memuat data...',
		class: className
	}: Props = $props();
</script>

{#if variant === 'inline'}
	<div class={cn('flex items-center justify-center gap-2.5 py-6 text-sm text-[#b99fa9]', className)}>
		<Loader2 class="size-4 animate-spin text-[#ff2b5e]" />
		<span>{label}</span>
	</div>
{:else if variant === 'cards'}
	<div class={cn('grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4', className)}>
		{#each Array(count) as _, i (i)}
			<div class="dxd-card rounded-xl p-5">
				<div class="flex items-center gap-3.5">
					<Skeleton class="size-11 rounded-xl" />
					<div class="flex-1 space-y-2">
						<Skeleton class="h-6 w-20" />
						<Skeleton class="h-3.5 w-28" />
					</div>
				</div>
			</div>
		{/each}
	</div>
{:else if variant === 'table'}
	<div class={cn('dxd-card space-y-3 rounded-xl p-5', className)}>
		<Skeleton class="h-8 w-full rounded-lg" />
		{#each Array(count) as _, i (i)}
			<Skeleton class="h-11 w-full rounded-lg opacity-75" />
		{/each}
	</div>
{:else}
	<div class={cn('space-y-4', className)}>
		<Skeleton class="h-36 w-full rounded-2xl" />
		<div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
			{#each Array(4) as _, i (i)}
				<Skeleton class="h-24 w-full rounded-xl" />
			{/each}
		</div>
		<Skeleton class="h-64 w-full rounded-2xl" />
	</div>
{/if}
