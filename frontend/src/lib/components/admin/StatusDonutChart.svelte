<script lang="ts">
	import type { StatusBreakdown } from '$lib/types/api';
	import { formatNumberId } from '$lib/utils/format';

	interface Props {
		breakdown: StatusBreakdown;
	}

	let { breakdown }: Props = $props();

	const radius = 46;
	const cx = 60;
	const cy = 60;
	const circumference = 2 * Math.PI * radius;

	const segments = $derived.by(() => {
		const raw = [
			{
				key: '2xx',
				label: '2xx OK',
				count: breakdown.ok_2xx ?? 0,
				pct: breakdown.ok_pct ?? 0,
				color: '#22c55e'
			},
			{
				key: '400',
				label: '400 Bad Req',
				count: breakdown.bad_400 ?? 0,
				pct: breakdown.bad_pct ?? 0,
				color: '#f59e0b'
			},
			{
				key: '401',
				label: '401 Unauth',
				count: breakdown.unauth_401 ?? 0,
				pct: breakdown.unauth_pct ?? 0,
				color: '#ef4444'
			},
			{
				key: '500',
				label: '500 Server Err',
				count: breakdown.err_500 ?? 0,
				pct: breakdown.err_pct ?? 0,
				color: '#9333ea'
			}
		];

		let offset = 0;
		return raw.map((seg) => {
			const clampedPct = breakdown.total > 0 ? Math.max(0, Math.min(100, seg.pct)) : 0;
			const length = (clampedPct / 100) * circumference;
			const dashOffset = -offset;
			offset += length;
			return {
				...seg,
				pct: clampedPct,
				length,
				dashOffset
			};
		});
	});
</script>

<div class="flex flex-col items-center gap-4">
	<!-- Donut SVG Ring -->
	<div class="relative flex size-[124px] shrink-0 items-center justify-center">
		<svg
			viewBox="0 0 120 120"
			class="size-full"
			role="img"
			aria-label="Distribusi status respons HTTP"
		>
			<!-- Base obsidian ring -->
			<circle
				{cx}
				{cy}
				r={radius}
				fill="none"
				stroke="rgba(255,255,255,0.08)"
				stroke-width="14"
			/>

			{#if breakdown.total > 0}
				{#each segments as seg (seg.key)}
					{#if seg.length > 0}
						<circle
							{cx}
							{cy}
							r={radius}
							fill="none"
							stroke={seg.color}
							stroke-width="14"
							stroke-dasharray="{seg.length} {Math.max(0, circumference - seg.length)}"
							stroke-dashoffset={seg.dashOffset}
							transform="rotate(-90 {cx} {cy})"
							class="transition-all duration-300"
						/>
					{/if}
				{/each}
			{/if}
		</svg>

		<div class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center px-3 text-center">
			<span class="truncate text-lg font-extrabold leading-tight text-white">
				{formatNumberId(breakdown.total)}
			</span>
			<span class="mt-0.5 text-[10px] font-medium text-[#9b808b]">Total Request</span>
		</div>
	</div>

	<!-- Legend -->
	<div class="w-full min-w-0 space-y-2">
		{#each segments as seg (seg.key)}
			<div class="flex items-center justify-between gap-2 text-xs">
				<div class="flex min-w-0 items-center gap-2">
					<span
						class="size-2.5 shrink-0 rounded-full"
						style:background-color={seg.color}
						style:box-shadow="0 0 8px {seg.color}66"
					></span>
					<span class="whitespace-nowrap text-[#dac6ce]">{seg.label}</span>
				</div>
				<div class="flex shrink-0 items-center gap-1.5 font-mono">
					<span class="text-[11px] text-[#8f727e]">({formatNumberId(seg.count)})</span>
					<span class="w-11 text-right font-semibold text-white">{seg.pct.toFixed(1)}%</span>
				</div>
			</div>
		{/each}

		{#if breakdown.total === 0}
			<p class="pt-1 text-center text-[11px] text-[#8f727e]">Belum ada respons API tercatat.</p>
		{/if}
	</div>
</div>
