<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import AdminLayout from '$lib/layouts/AdminLayout.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import { session } from '$lib/stores/session.svelte';

	interface Props {
		children: Snippet;
	}

	let { children }: Props = $props();

	onMount(() => {
		session.loadSession();
	});

	$effect(() => {
		if (!session.initialized) return;
		if (!session.isAuthenticated) {
			const next = `${page.url.pathname}${page.url.search}`;
			goto(`/login?next=${encodeURIComponent(next)}`, { replaceState: true });
			return;
		}
		if (!session.isAdmin) {
			goto('/docs?error=admin_only', { replaceState: true });
		}
	});
</script>

{#if !session.initialized || session.loading}
	<div class="dxd-surface flex min-h-screen items-center justify-center p-6">
		<div class="w-full max-w-md">
			<LoadingState variant="inline" label="Memverifikasi akses Administrator..." />
		</div>
	</div>
{:else if session.isAuthenticated && session.isAdmin}
	<AdminLayout>
		{@render children()}
	</AdminLayout>
{/if}
