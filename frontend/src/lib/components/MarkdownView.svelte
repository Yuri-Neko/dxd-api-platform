<script lang="ts">
	import { renderMarkdown } from '$lib/utils/markdown';
	import { cn } from '$lib/utils/cn';

	interface Props {
		content: string;
		class?: string;
	}

	let { content, class: className }: Props = $props();

	const rendered = $derived(renderMarkdown(content));
</script>

<div class={cn('dxd-markdown break-words', className)}>
	<!-- Safe: renderMarkdown escapes all raw HTML before formatting markdown -->
	<!-- eslint-disable-next-line svelte/no-at-html-tags -->
	{@html rendered}
</div>
