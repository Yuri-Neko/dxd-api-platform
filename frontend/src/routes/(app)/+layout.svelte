<script lang="ts">
	import { onMount, type Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import AppLayout from '$lib/layouts/AppLayout.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import { session } from '$lib/stores/session.svelte';
	import { toast } from '$lib/components/ui/sonner';

	interface Props {
		children: Snippet;
	}

	let { children }: Props = $props();
	let adminNoticeShown = $state(false);

	onMount(() => {
		session.loadSession();
	});

	$effect(() => {
		if (session.initialized && !session.isAuthenticated) {
			const next = `${page.url.pathname}${page.url.search}`;
			goto(`/login?next=${encodeURIComponent(next)}`, { replaceState: true });
		}
	});

	$effect(() => {
		if (!adminNoticeShown && page.url.searchParams.get('error') === 'admin_only') {
			adminNoticeShown = true;
			toast.error('Akses ditolak. Halaman tersebut khusus Administrator.');
		}
	});
</script>

{#if !session.initialized || session.loading}
	<div class="dxd-surface flex min-h-screen items-center justify-center p-6">
		<div class="w-full max-w-md">
			<LoadingState variant="inline" label="Memverifikasi sesi pengguna..." />
		</div>
	</div>
{:else if session.isAuthenticated}
	<AppLayout>
		{@render children()}
	</AppLayout>
{/if}
