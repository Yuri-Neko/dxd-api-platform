<script lang="ts">
	import { ChevronLeft, ChevronRight } from 'lucide-svelte';
	import { Button } from '$lib/components/ui/button';
	import { cn } from '$lib/utils/cn';

	interface Props {
		page: number;
		totalItems: number;
		pageSize?: number;
		onPageChange: (page: number) => void;
		class?: string;
	}

	let { page, totalItems, pageSize = 10, onPageChange, class: className }: Props = $props();

	const totalPages = $derived(Math.max(1, Math.ceil(totalItems / pageSize)));
	const startItem = $derived(totalItems === 0 ? 0 : (page - 1) * pageSize + 1);
	const endItem = $derived(Math.min(totalItems, page * pageSize));

	const visiblePages = $derived.by(() => {
		const pages: number[] = [];
		const start = Math.max(1, page - 2);
		const end = Math.min(totalPages, page + 2);
		for (let i = start; i <= end; i++) {
			pages.push(i);
		}
		return pages;
	});
</script>

{#if totalItems > 0}
	<div
		class={cn(
			'flex flex-col items-center justify-between gap-3 pt-2 text-xs text-[#9b808b] sm:flex-row',
			className
		)}
	>
		<p>
			Menampilkan <span class="font-semibold text-white">{startItem}–{endItem}</span> dari
			<span class="font-semibold text-white">{totalItems}</span> data
		</p>

		{#if totalPages > 1}
			<div class="flex flex-wrap items-center justify-center gap-1.5">
				<Button
					variant="outline"
					size="sm"
					disabled={page <= 1}
					onclick={() => onPageChange(page - 1)}
					aria-label="Halaman sebelumnya"
				>
					<ChevronLeft class="size-3.5" />
					<span class="hidden sm:inline">Sebelumnya</span>
				</Button>

				{#each visiblePages as p (p)}
					<Button
						variant={p === page ? 'default' : 'outline'}
						size="sm"
						class="min-w-8 px-2.5"
						onclick={() => onPageChange(p)}
					>
						{p}
					</Button>
				{/each}

				<Button
					variant="outline"
					size="sm"
					disabled={page >= totalPages}
					onclick={() => onPageChange(page + 1)}
					aria-label="Halaman berikutnya"
				>
					<span class="hidden sm:inline">Berikutnya</span>
					<ChevronRight class="size-3.5" />
				</Button>
			</div>
		{/if}
	</div>
{/if}
