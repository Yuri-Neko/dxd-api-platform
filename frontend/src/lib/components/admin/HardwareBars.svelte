<script lang="ts">
	import { Cpu, HardDrive, MemoryStick } from 'lucide-svelte';
	import type { HardwareUsage } from '$lib/types/api';

	interface Props {
		usage: HardwareUsage;
	}

	let { usage }: Props = $props();

	function clampPct(val: number | null | undefined): number {
		if (val === null || val === undefined || Number.isNaN(val)) return 0;
		return Math.max(0, Math.min(100, Math.round(val)));
	}

	const rows = $derived([
		{
			key: 'cpu',
			label: 'CPU',
			pct: clampPct(usage.cpu_percent),
			icon: Cpu,
			color: clampPct(usage.cpu_percent) >= 90 ? '#ff2b5e' : '#22c55e'
		},
		{
			key: 'ram',
			label: 'RAM',
			pct: clampPct(usage.ram_percent),
			icon: MemoryStick,
			color: clampPct(usage.ram_percent) >= 90 ? '#ff2b5e' : '#2dd4bf'
		},
		{
			key: 'disk',
			label: 'Disk',
			pct: clampPct(usage.disk_percent),
			icon: HardDrive,
			color: clampPct(usage.disk_percent) >= 90 ? '#ff2b5e' : '#f59e0b'
		}
	]);
</script>

<div class="space-y-2.5">
	{#each rows as row (row.key)}
		{@const Icon = row.icon}
		<div class="grid grid-cols-[62px_38px_1fr] items-center gap-2 text-xs">
			<div class="flex items-center gap-1.5 text-[#9b808b]">
				<Icon class="size-3.5 shrink-0 text-[#b99fa9]" />
				<span>{row.label}</span>
			</div>
			<span class="font-mono font-bold text-white">{row.pct}%</span>
			<div class="h-2 w-full overflow-hidden rounded-full bg-white/10">
				<div
					class="h-full rounded-full transition-all duration-300"
					style:width="{row.pct}%"
					style:background-color={row.color}
					style:box-shadow="0 0 10px {row.color}66"
				></div>
			</div>
		</div>
	{/each}
</div>
