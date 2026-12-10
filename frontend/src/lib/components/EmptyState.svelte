<script lang="ts">
	import type { Snippet } from 'svelte';
	import { Inbox } from 'lucide-svelte';
	import { cn, type IconComponent } from '$lib/utils/cn';

	interface Props {
		title: string;
		description?: string;
		icon?: IconComponent;
		action?: Snippet;
		class?: string;
	}

	let { title, description, icon: Icon = Inbox, action, class: className }: Props = $props();
</script>

<div
	class={cn(
		'dxd-card flex flex-col items-center justify-center rounded-2xl px-6 py-12 text-center',
		className
	)}
>
	<div
		class="mb-4 flex size-14 items-center justify-center rounded-2xl border border-[#ff2b5e]/30 bg-[#ff2b5e]/10 text-[#ff2b5e]"
	>
		<Icon class="size-7" />
	</div>
	<h3 class="text-base font-bold text-white">{title}</h3>
	{#if description}
		<p class="mt-1.5 max-w-md text-sm text-[#9b808b]">{description}</p>
	{/if}
	{#if action}
		<div class="mt-5 flex flex-wrap items-center justify-center gap-2">
			{@render action()}
		</div>
	{/if}
</div>
