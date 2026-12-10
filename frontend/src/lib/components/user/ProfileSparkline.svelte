<script lang="ts">
	import type { DailyRequestPoint } from '$lib/types/api';
	import { formatNumberId } from '$lib/utils/format';
	import { cn } from '$lib/utils/cn';

	interface Props {
		points: DailyRequestPoint[];
		mode?: 'area' | 'bar';
		height?: number;
		class?: string;
	}

	let { points, mode = 'area', height = 160, class: className }: Props = $props();

	let hoveredIndex = $state<number | null>(null);

	const W = 560;
	const H = 160;
	const padL = 24;
	const padR = 24;
	const padT = 18;
	const padB = 30;
	const plotW = W - padL - padR;
	const plotH = H - padT - padB;

	const totalCount = $derived(points.reduce((sum, p) => sum + (Number(p.count) || 0), 0));
	const maxVal = $derived.by(() => {
		const peak = points.reduce((m, p) => Math.max(m, Number(p.count) || 0), 0);
		return peak > 0 ? peak : 1;
	});

	interface ComputedPoint extends DailyRequestPoint {
		x: number;
		y: number;
		barHeight: number;
		barY: number;
	}

	const computed = $derived.by<ComputedPoint[]>(() => {
		if (!points.length) return [];
		const step = points.length > 1 ? plotW / (points.length - 1) : 0;
		return points.map((p, i) => {
			const count = Number(p.count) || 0;
			const ratio = totalCount > 0 ? count / maxVal : 0;
			const x = points.length > 1 ? padL + i * step : W / 2;
			const y = padT + (1 - ratio) * plotH;
			const barHeight = Math.max(count > 0 ? 4 : 2, ratio * plotH);
			const barY = H - padB - barHeight;
			return {
				...p,
				count,
				x,
				y,
				barHeight,
				barY
			};
		});
	});

	const linePath = $derived.by(() => {
		if (!computed.length) return '';
		if (computed.length === 1) {
			return `M ${padL} ${computed[0].y} L ${W - padR} ${computed[0].y}`;
		}
		let d = `M ${computed[0].x} ${computed[0].y}`;
		for (let i = 0; i < computed.length - 1; i++) {
			const curr = computed[i];
			const next = computed[i + 1];
			const mx = (curr.x + next.x) / 2;
			d += ` C ${mx} ${curr.y}, ${mx} ${next.y}, ${next.x} ${next.y}`;
		}
		return d;
	});

	const areaPath = $derived.by(() => {
		if (!computed.length || !linePath) return '';
		const first = computed[0];
		const last = computed[computed.length - 1];
		const baseY = H - padB;
		if (computed.length === 1) {
			return `${linePath} L ${W - padR} ${baseY} L ${padL} ${baseY} Z`;
		}
		return `${linePath} L ${last.x} ${baseY} L ${first.x} ${baseY} Z`;
	});

	const barWidth = $derived.by(() => {
		if (computed.length <= 1) return 38;
		return Math.min(40, Math.max(16, (plotW / computed.length) * 0.56));
	});

	const activePoint = $derived(hoveredIndex !== null ? computed[hoveredIndex] ?? null : null);
	const gradientId = `dxd-spark-${Math.random().toString(36).slice(2, 8)}`;
</script>

<div class={cn('w-full min-w-0', className)}>
	{#if !points.length}
		<div
			class="flex h-32 items-center justify-center rounded-xl border border-dashed border-[#ff2b5e]/20 bg-[#0d0408]/60 px-4 text-center text-xs text-[#9b808b]"
		>
			Belum ada data trafik harian yang tercatat.
		</div>
	{:else}
		<div class="relative w-full">
			{#if activePoint}
				<div
					class="mb-2 flex items-center justify-between rounded-lg border border-[#ff2b5e]/30 bg-[#18070f]/95 px-3 py-1.5 text-xs"
				>
					<span class="text-[#dac6ce]">{activePoint.full_date} ({activePoint.label})</span>
					<span class="font-mono font-bold text-[#ff2b5e]">
						{formatNumberId(activePoint.count)} request
					</span>
				</div>
			{:else if totalCount === 0}
				<div
					class="mb-2 flex items-center justify-between rounded-lg border border-white/8 bg-[#12050a]/80 px-3 py-1.5 text-[11px] text-[#9b808b]"
				>
					<span>Belum ada request tercatat dalam 7 hari terakhir (0 request).</span>
					<span class="font-mono text-[#dac6ce]">0 req</span>
				</div>
			{/if}

			<svg
				viewBox="0 0 {W} {H}"
				style:height="{height}px"
				class="w-full overflow-visible select-none"
				role="img"
				aria-label="Grafik request API 7 hari terakhir"
			>
				<defs>
					<linearGradient id={gradientId} x1="0" y1="0" x2="0" y2="1">
						<stop offset="0%" stop-color="#ff2b5e" stop-opacity="0.45" />
						<stop offset="100%" stop-color="#ff2b5e" stop-opacity="0.02" />
					</linearGradient>
				</defs>

				<!-- Subtle horizontal guide lines -->
				{#each [0, 0.5, 1] as frac (frac)}
					{@const gy = padT + frac * plotH}
					<line
						x1={padL}
						y1={gy}
						x2={W - padR}
						y2={gy}
						stroke="rgba(255,43,94,0.12)"
						stroke-dasharray="3 4"
						stroke-width="1"
					/>
				{/each}

				{#if mode === 'bar'}
					{#each computed as pt, i (pt.full_date)}
						{@const isHovered = hoveredIndex === i}
						<g
							role="presentation"
							onmouseenter={() => (hoveredIndex = i)}
							onmouseleave={() => (hoveredIndex = null)}
							class="cursor-pointer"
						>
							<rect
								x={pt.x - barWidth / 2}
								y={pt.barY}
								width={barWidth}
								height={pt.barHeight}
								rx="6"
								fill={pt.count > 0
									? isHovered
										? '#ff4d79'
										: '#ff2b5e'
									: 'rgba(255,43,94,0.18)'}
								opacity={pt.count > 0 ? (isHovered ? 1 : 0.85) : 0.55}
							/>
							{#if pt.count > 0}
								<text
									x={pt.x}
									y={Math.max(12, pt.barY - 6)}
									text-anchor="middle"
									fill="#f3e4ea"
									font-size="10"
									font-weight="600"
								>
									{pt.count}
								</text>
							{/if}
							<text
								x={pt.x}
								y={H - 8}
								text-anchor="middle"
								fill={isHovered ? '#ffffff' : '#9b808b'}
								font-size="10.5"
							>
								{pt.label}
							</text>
							<title>{pt.full_date}: {pt.count} request</title>
						</g>
					{/each}
				{:else}
					<!-- Area + smooth line -->
					{#if areaPath}
						<path d={areaPath} fill="url(#{gradientId})" />
					{/if}
					{#if linePath}
						<path
							d={linePath}
							fill="none"
							stroke="#ff2b5e"
							stroke-width="2.5"
							stroke-linecap="round"
							stroke-linejoin="round"
						/>
					{/if}

					{#each computed as pt, i (pt.full_date)}
						{@const isHovered = hoveredIndex === i}
						<g
							role="presentation"
							onmouseenter={() => (hoveredIndex = i)}
							onmouseleave={() => (hoveredIndex = null)}
							class="cursor-pointer"
						>
							<!-- Invisible hit zone for easy hover -->
							<rect
								x={pt.x - 22}
								y={padT}
								width="44"
								height={plotH + padB}
								fill="transparent"
							/>
							{#if isHovered}
								<line
									x1={pt.x}
									y1={padT}
									x2={pt.x}
									y2={H - padB}
									stroke="rgba(255,43,94,0.38)"
									stroke-width="1"
								/>
							{/if}
							<circle
								cx={pt.x}
								cy={pt.y}
								r={isHovered ? 5.5 : 4}
								fill={isHovered ? '#ff2b5e' : '#ffffff'}
								stroke="#ff2b5e"
								stroke-width="2.2"
							/>
							<text
								x={pt.x}
								y={H - 8}
								text-anchor="middle"
								fill={isHovered ? '#ffffff' : '#9b808b'}
								font-size="10.5"
							>
								{pt.label}
							</text>
							<title>{pt.full_date}: {pt.count} request</title>
						</g>
					{/each}
				{/if}
			</svg>
		</div>
	{/if}
</div>
