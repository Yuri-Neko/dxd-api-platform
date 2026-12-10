<script lang="ts">
	import type { Snippet } from 'svelte';
	import { cn } from '$lib/utils/cn';
	import { resolveAssetUrl } from '$lib/utils/assets';

	interface Props {
		eyebrow?: string;
		title: string;
		accentTitle?: string;
		subtitle?: string;
		image?: string;
		imageAlt?: string;
		actions?: Snippet;
		badge?: Snippet;
		class?: string;
	}

	let {
		eyebrow,
		title,
		accentTitle,
		subtitle,
		image = '/images/hero-rias.png',
		imageAlt = 'High School DxD Artwork',
		actions,
		badge,
		class: className
	}: Props = $props();

	const resolvedImg = $derived(resolveAssetUrl(image, '/images/hero-rias.png'));
</script>

<section
	class={cn(
		'relative overflow-hidden rounded-2xl border border-[#ff2b5e]/28 bg-[#12040a] shadow-[0_14px_40px_rgba(0,0,0,0.48)]',
		className
	)}
>
	<!-- Right HD character artwork with crimson-obsidian fade -->
	<div class="pointer-events-none absolute inset-0 z-0">
		<img
			src={resolvedImg}
			alt={imageAlt}
			class="h-full w-full object-cover object-right opacity-55 sm:opacity-75"
		/>
		<div
			class="absolute inset-0 bg-gradient-to-r from-[#0e0307] via-[#0e0307]/90 to-[#0e0307]/20 sm:via-[#0e0307]/82 sm:to-transparent"
		></div>
		<div
			class="absolute inset-0 bg-gradient-to-t from-[#0e0307]/90 via-transparent to-[#ff2b5e]/10"
		></div>
	</div>

	<div class="relative z-10 flex flex-col justify-between gap-4 p-5 sm:p-7 lg:p-8">
		<div class="max-w-2xl space-y-2.5">
			{#if eyebrow || badge}
				<div class="flex flex-wrap items-center gap-2">
					{#if eyebrow}
						<span
							class="inline-flex items-center rounded-full border border-[#ff2b5e]/35 bg-[#871030]/35 px-3 py-0.5 text-[11px] font-bold tracking-wider text-[#fda4af] uppercase"
						>
							{eyebrow}
						</span>
					{/if}
					{#if badge}
						{@render badge()}
					{/if}
				</div>
			{/if}

			<h1
				class="text-2xl font-extrabold italic tracking-tight text-white drop-shadow-[0_4px_16px_rgba(0,0,0,0.7)] sm:text-3xl lg:text-4xl"
			>
				{title}{#if accentTitle}{' '}<span class="text-[#ff2b5e] dxd-crimson-glow">{accentTitle}</span>{/if}
			</h1>

			{#if subtitle}
				<p class="max-w-xl text-sm leading-relaxed text-[#e2ced6] sm:text-[15px]">
					{subtitle}
				</p>
			{/if}
		</div>

		{#if actions}
			<div class="flex flex-wrap items-center gap-2.5 pt-1">
				{@render actions()}
			</div>
		{/if}
	</div>
</section>
