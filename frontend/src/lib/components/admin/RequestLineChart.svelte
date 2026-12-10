<script lang="ts">
	import type { DailyRequestPoint } from '$lib/types/api';
	import { formatNumberId } from '$lib/utils/format';

	interface Props {
		points: DailyRequestPoint[];
		height?: number;
	}

	let { points, height = 210 }: Props = $props();

	const W = 520;
	const H = 205;
	const padL = 44;
	const padR = 18;
	const padT = 36;
	const padB = 28;

	let hoveredIndex = $state<number | null>(null);

	const totalRequests = $derived(points.reduce((sum, p) => sum + (p.count || 0), 0));

	const niceMax = $derived.by(() => {
		const rawMax = Math.max(...points.map((p) => p.count || 0), 0);
		if (rawMax <= 4) return 4;
		if (rawMax <= 20) return Math.ceil(rawMax / 4) * 4;
		const magnitude = Math.pow(10, Math.floor(Math.log10(rawMax)));
		const step = magnitude / 2;
		return Math.ceil(rawMax / step) * step;
	});

	const coords = $derived.by(() => {
		if (!points.length) return [];
		const spanX = W - padL - padR;
		const spanY = H - padT - padB;
		const stepX = points.length > 1 ? spanX / (points.length - 1) : 0;

		return points.map((p, i) => {
			const x = points.length === 1 ? padL + spanX / 2 : padL + i * stepX;
			const ratio = niceMax > 0 ? Math.min(1, Math.max(0, (p.count || 0) / niceMax)) : 0;
			const y = padT + (1 - ratio) * spanY;
			return { ...p, x, y, index: i };
		});
	});

	const linePath = $derived.by(() => {
		if (!coords.length) return '';
		if (coords.length === 1) {
			return `M ${padL} ${coords[0].y} L ${W - padR} ${coords[0].y}`;
		}
		let d = `M ${coords[0].x.toFixed(1)} ${coords[0].y.toFixed(1)}`;
		for (let i = 0; i < coords.length - 1; i++) {
			const c = coords[i];
			const n = coords[i + 1];
			const mx = ((c.x + n.x) / 2).toFixed(1);
			d += ` C ${mx} ${c.y.toFixed(1)}, ${mx} ${n.y.toFixed(1)}, ${n.x.toFixed(1)} ${n.y.toFixed(1)}`;
		}
		return d;
	});

	const areaPath = $derived.by(() => {
		if (!coords.length || !linePath) return '';
		const bottomY = (H - padB).toFixed(1);
		if (coords.length === 1) {
			return `${linePath} L ${W - padR} ${bottomY} L ${padL} ${bottomY} Z`;
		}
		return `${linePath} L ${coords[coords.length - 1].x.toFixed(1)} ${bottomY} L ${coords[0].x.toFixed(1)} ${bottomY} Z`;
	});

	const yTicks = $derived.by(() => {
		const spanY = H - padT - padB;
		return [0, 0.25, 0.5, 0.75, 1].map((t) => {
			const value = Math.round(niceMax * t);
			const y = padT + (1 - t) * spanY;
			return { value, y };
		});
	});

	const activePoint = $derived.by(() => {
		if (!coords.length) return null;
		if (hoveredIndex !== null && coords[hoveredIndex]) {
			return coords[hoveredIndex];
		}
		// Default highlight: latest peak or last day
		return coords.reduce((best, curr) => (curr.count >= best.count ? curr : best), coords[coords.length - 1]);
	});

	function formatTick(v: number): string {
		if (v >= 1_000_000) return `${(v / 1_000_000).toFixed(v % 1_000_000 === 0 ? 0 : 1)}M`;
		if (v >= 1_000) return `${(v / 1_000).toFixed(v % 1_000 === 0 ? 0 : 1)}K`;
		return String(v);
	}
</script>

{#if !points.length}
	<div class="flex h-[200px] items-center justify-center rounded-xl border border-dashed border-[#ff2b5e]/20 bg-[#0f0408]/60 text-xs text-[#9b808b]">
		Belum ada data permintaan 7 hari terakhir.
	</div>
{:else}
	<div class="relative w-full select-none">
		<!-- Floating Neon Tooltip -->
		{#if activePoint}
			<div
				class="pointer-events-none absolute top-0 right-1 z-10 rounded-lg border border-[#ff2b5e]/50 bg-[#1a0810]/95 px-2.5 py-1.5 shadow-[0_6px_20px_rgba(0,0,0,0.6)] backdrop-blur-sm"
			>
				<p class="text-[10px] font-medium text-[#9b808b]">{activePoint.full_date}</p>
				<p class="text-xs font-extrabold text-white">
					{formatNumberId(activePoint.count)} <span class="font-medium text-[#fda4af]">request</span>
				</p>
			</div>
		{/if}

		{#if totalRequests === 0}
			<div class="pointer-events-none absolute top-1 left-12 z-10 rounded-md border border-white/10 bg-[#190810]/90 px-2 py-0.5 text-[10px] text-[#9b808b]">
				0 request tercatat dalam 7 hari terakhir
			</div>
		{/if}

		<svg
			viewBox="0 0 {W} {H}"
			style:height="{height}px"
			class="w-full overflow-visible"
			role="img"
			aria-label="Grafik jumlah request API 7 hari terakhir"
		>
			<defs>
				<linearGradient id="dxdCrimsonArea" x1="0" y1="0" x2="0" y2="1">
					<stop offset="0%" stop-color="#ff2b5e" stop-opacity="0.46" />
					<stop offset="75%" stop-color="#e11d48" stop-opacity="0.12" />
					<stop offset="100%" stop-color="#ff2b5e" stop-opacity="0.01" />
				</linearGradient>
				<filter id="dxdNeonLineGlow" x="-15%" y="-25%" width="130%" height="150%">
					<feGaussianBlur stdDeviation="2.6" result="blur" />
					<feMerge>
						<feMergeNode in="blur" />
						<feMergeNode in="SourceGraphic" />
					</feMerge>
				</filter>
			</defs>

			<!-- Horizontal Grid & Y Labels -->
			{#each yTicks as tick (tick.value + '-' + tick.y)}
				<line
					x1={padL}
					y1={tick.y}
					x2={W - padR}
					y2={tick.y}
					stroke="rgba(255,43,94,0.13)"
					stroke-width="1"
					stroke-dasharray={tick.value === 0 ? undefined : '3 4'}
				/>
				<text
					x={padL - 8}
					y={tick.y + 3.5}
					text-anchor="end"
					fill="#8f727e"
					font-size="10"
					font-family="var(--font-mono)"
				>
					{formatTick(tick.value)}
				</text>
			{/each}

			<!-- Vertical Guide Line for Active Point -->
			{#if activePoint}
				<line
					x1={activePoint.x}
					y1={padT}
					x2={activePoint.x}
					y2={H - padB}
					stroke="rgba(255,43,94,0.28)"
					stroke-width="1"
					stroke-dasharray="3 3"
				/>
			{/if}

			<!-- Gradient Area Fill -->
			<path d={areaPath} fill="url(#dxdCrimsonArea)" />

			<!-- Neon Line -->
			<path
				d={linePath}
				fill="none"
				stroke="#ff2b5e"
				stroke-width="2.5"
				stroke-linecap="round"
				stroke-linejoin="round"
				filter="url(#dxdNeonLineGlow)"
			/>

			<!-- Data Points & Hover Targets -->
			{#each coords as pt (pt.full_date)}
				{@const isActive = activePoint?.index === pt.index}
				<g
					role="button"
					tabindex="0"
					aria-label="{pt.full_date}: {formatNumberId(pt.count)} request"
					class="cursor-pointer outline-none"
					onmouseenter={() => (hoveredIndex = pt.index)}
					onmouseleave={() => (hoveredIndex = null)}
					onfocus={() => (hoveredIndex = pt.index)}
					onblur={() => (hoveredIndex = null)}
				>
					<!-- Generous invisible hit zone -->
					<rect
						x={pt.x - 24}
						y={padT}
						width="48"
						height={H - padT - padB}
						fill="transparent"
					/>
					<circle
						cx={pt.x}
						cy={pt.y}
						r={isActive ? 10 : 7}
						fill={isActive ? 'rgba(255,43,94,0.32)' : 'rgba(255,43,94,0.16)'}
					/>
					<circle
						cx={pt.x}
						cy={pt.y}
						r={isActive ? 4.4 : 3.4}
						fill="#ffffff"
						stroke="#ff2b5e"
						stroke-width="2.2"
					/>
				</g>

				<!-- X Axis Date Label -->
				<text
					x={pt.x}
					y={H - 7}
					text-anchor="middle"
					fill={isActive ? '#ffffff' : '#9b808b'}
					font-weight={isActive ? '700' : '500'}
					font-size="10.5"
				>
					{pt.label}
				</text>
			{/each}
		</svg>
	</div>
{/if}
