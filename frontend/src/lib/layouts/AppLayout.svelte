<script lang="ts">
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import {
		Code2,
		History,
		LayoutDashboard,
		Shield,
		Terminal,
		User
	} from 'lucide-svelte';
	import AppSidebar, { type SidebarNavGroup } from '$lib/components/AppSidebar.svelte';
	import Topbar from '$lib/components/Topbar.svelte';
	import { session } from '$lib/stores/session.svelte';
	import { toast } from '$lib/components/ui/sonner';

	interface Props {
		children: Snippet;
	}

	let { children }: Props = $props();
	let mobileOpen = $state(false);

	const navGroups = $derived.by<SidebarNavGroup[]>(() => {
		const groups: SidebarNavGroup[] = [
			{
				label: 'Portal Developer',
				items: [
					{ label: 'Dashboard', href: '/docs', icon: LayoutDashboard, exact: true },
					{ label: 'Endpoint', href: '/endpoints', icon: Code2 },
					{ label: 'Playground', href: '/playground', icon: Terminal },
					{ label: 'Changelog', href: '/changelogs', icon: History },
					{ label: 'Profil', href: '/profile', icon: User }
				]
			}
		];

		if (session.isAdmin) {
			groups.push({
				label: 'Administrasi',
				items: [{ label: 'Admin Panel', href: '/admin', icon: Shield, dot: 'crimson' }]
			});
		}

		return groups;
	});

	async function handleLogout() {
		await session.logout();
		toast.success('Anda telah keluar dari sesi.');
		await goto('/login');
	}
</script>

<div class="dxd-surface min-h-screen text-white">
	<AppSidebar groups={navGroups} variant="app" bind:mobileOpen onLogout={handleLogout} />

	<div class="flex min-h-screen flex-col lg:pl-[244px]">
		<Topbar
			onOpenSidebar={() => (mobileOpen = true)}
			searchPlaceholder="Cari endpoint, contoh, atau panduan..."
		/>

		<main class="mx-auto w-full max-w-[1320px] flex-1 p-4 sm:p-6 lg:p-8">
			{@render children()}
		</main>
	</div>
</div>
