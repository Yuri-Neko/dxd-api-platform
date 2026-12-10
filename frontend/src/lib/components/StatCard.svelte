<script lang="ts">
	import { cn, type IconComponent } from '$lib/utils/cn';

	interface Props {
		label: string;
		value: string | number;
		hint?: string;
		icon?: IconComponent;
		href?: string;
		badge?: string;
		class?: string;
	}

	let { label, value, hint, icon: Icon, href, badge, class: className }: Props = $props();
</script>

{#snippet inner()}
	<div class="flex items-center gap-3.5 min-w-0">
		{#if Icon}
			<div
				class="flex size-11 shrink-0 items-center justify-center rounded-xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/12 text-[#ff2b5e] shadow-[inset_0_0_14px_rgba(255,43,94,0.12)]"
			>
				<Icon class="size-5" />
			</div>
		{/if}
		<div class="min-w-0 flex-1">
			<div class="flex flex-wrap items-center justify-between gap-1.5">
				<p class="truncate text-xs font-medium text-[#9b808b]">{label}</p>
				{#if badge}
					<span
						class="shrink-0 rounded-full border border-emerald-500/35 bg-emerald-500/12 px-2 py-0.5 text-[10.5px] font-semibold text-emerald-400"
					>
						{badge}
					</span>
				{/if}
			</div>
			<p class="mt-1 truncate text-lg font-extrabold tracking-tight text-white sm:text-xl">
				{value}
			</p>
			{#if hint}
				<p class="mt-0.5 truncate text-[11px] text-[#7c646e]">{hint}</p>
			{/if}
		</div>
	</div>
{/snippet}

{#if href}
	<a
		{href}
		class={cn(
			'dxd-card dxd-card-interactive block rounded-xl p-4 sm:p-5 no-underline',
			className
		)}
	>
		{@render inner()}
	</a>
{:else}
	<div class={cn('dxd-card rounded-xl p-4 sm:p-5', className)}>
		{@render inner()}
	</div>
{/if}
