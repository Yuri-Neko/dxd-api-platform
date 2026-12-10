<script lang="ts">
	import { cn } from '$lib/utils/cn';

	interface Props {
		method: string;
		size?: 'sm' | 'md';
		class?: string;
	}

	let { method, size = 'sm', class: className }: Props = $props();

	const normalized = $derived(method.trim().toUpperCase());

	const colorClass = $derived.by(() => {
		switch (normalized) {
			case 'GET':
				return 'bg-blue-500/20 text-blue-300 border-blue-500/45';
			case 'POST':
				return 'bg-purple-500/25 text-purple-300 border-purple-500/45';
			case 'PUT':
			case 'PATCH':
				return 'bg-amber-500/20 text-amber-300 border-amber-500/45';
			case 'DELETE':
				return 'bg-rose-600/25 text-rose-300 border-[#ff2b5e]/50';
			default:
				return 'bg-zinc-500/20 text-zinc-300 border-zinc-500/40';
		}
	});
</script>

<span
	class={cn(
		'inline-flex shrink-0 items-center justify-center rounded-md border font-mono font-bold tracking-wider uppercase',
		size === 'sm' ? 'min-w-[54px] px-2 py-0.5 text-[11px]' : 'min-w-[64px] px-2.5 py-1 text-xs',
		colorClass,
		className
	)}
>
	{normalized}
</span>
