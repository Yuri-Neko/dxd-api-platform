<script lang="ts">
	import '../app.css';
	import { onMount, type Snippet } from 'svelte';
	import { session } from '$lib/stores/session.svelte';
	import { Toaster } from '$lib/components/ui/sonner';

	interface Props {
		children: Snippet;
	}

	let { children }: Props = $props();

	onMount(() => {
		session.loadSession();
	});
</script>

{@render children()}
<Toaster />
