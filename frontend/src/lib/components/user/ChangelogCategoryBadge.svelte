<script lang="ts">
	import {
		Bug,
		Layers,
		Rocket,
		ShieldAlert,
		Sparkles,
		TrendingUp
	} from 'lucide-svelte';
	import { cn } from '$lib/utils/cn';

	interface Props {
		category: string;
		class?: string;
	}

	let { category, class: className }: Props = $props();

	const meta = $derived.by(() => {
		const norm = category.trim().toLowerCase();
		if (norm.includes('rilis utama') || norm.includes('major')) {
			return {
				icon: Rocket,
				cls: 'border-emerald-500/40 bg-emerald-500/15 text-emerald-300'
			};
		}
		if (norm.includes('fitur')) {
			return {
				icon: Sparkles,
				cls: 'border-sky-500/40 bg-sky-500/15 text-sky-300'
			};
		}
		if (norm.includes('peningkatan') || norm.includes('performa')) {
			return {
				icon: TrendingUp,
				cls: 'border-purple-500/40 bg-purple-500/18 text-purple-300'
			};
		}
		if (norm.includes('perbaikan') || norm.includes('fix')) {
			return {
				icon: Bug,
				cls: 'border-amber-500/40 bg-amber-500/15 text-amber-300'
			};
		}
		if (norm.includes('keamanan') || norm.includes('security')) {
			return {
				icon: ShieldAlert,
				cls: 'border-[#ff2b5e]/50 bg-[#ff2b5e]/18 text-[#fda4af]'
			};
		}
		return {
			icon: Layers,
			cls: 'border-white/15 bg-white/8 text-[#dac6ce]'
		};
	});

	const IconComp = $derived(meta.icon);
</script>

<span
	class={cn(
		'inline-flex shrink-0 items-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-semibold whitespace-nowrap',
		meta.cls,
		className
	)}
>
	<IconComp class="size-3 shrink-0" />
	<span>{category || 'Lainnya'}</span>
</span>
