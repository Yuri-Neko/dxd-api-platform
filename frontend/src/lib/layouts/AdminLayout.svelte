<script lang="ts">
	import type { Snippet } from 'svelte';
	import { goto } from '$app/navigation';
	import {
		Activity,
		BookOpen,
		Code2,
		Database,
		FileText,
		History,
		KeyRound,
		LayoutDashboard,
		ScrollText,
		Settings,
		Users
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

	const adminGroups: SidebarNavGroup[] = [
		{
			label: 'Manajemen',
			items: [
				{ label: 'Dashboard', href: '/admin', icon: LayoutDashboard, exact: true },
				{ label: 'Manajemen User', href: '/admin/users', icon: Users },
				{ label: 'API Endpoint', href: '/admin/endpoints', icon: Code2 },
				{ label: 'API Key', href: '/admin/keys', icon: KeyRound },
				{ label: 'Changelog', href: '/admin/changelogs', icon: History },
				{ label: 'Konten Docs', href: '/admin/docs', icon: FileText },
				{ label: 'Statistik & Log', href: '/admin/logs', icon: ScrollText },
				{ label: 'Pengaturan', href: '/admin/settings', icon: Settings }
			]
		},
		{
			label: 'Sistem',
			items: [
				{ label: 'Monitoring', href: '/admin/monitoring', icon: Activity, dot: 'green' },
				{ label: 'Backup', href: '/admin/backup', icon: Database }
			]
		},
		{
			label: 'Portal',
			items: [{ label: 'Lihat Docs', href: '/docs', icon: BookOpen }]
		}
	];

	function handleAdminSearch(q: string) {
		if (q) {
			goto(`/admin/logs?q=${encodeURIComponent(q)}`);
		} else {
			goto('/admin/logs');
		}
	}

	async function handleLogout() {
		await session.logout();
		toast.success('Sesi administrator berakhir.');
		await goto('/login');
	}
</script>

<div class="dxd-surface min-h-screen text-white">
	<AppSidebar groups={adminGroups} variant="admin" bind:mobileOpen onLogout={handleLogout} />

	<div class="flex min-h-screen flex-col lg:pl-[244px]">
		<Topbar
			onOpenSidebar={() => (mobileOpen = true)}
			searchPlaceholder="Cari user, endpoint, log, atau dokumen..."
			onSearch={handleAdminSearch}
		/>

		<main class="mx-auto w-full max-w-[1380px] flex-1 p-4 sm:p-6 lg:p-8">
			{@render children()}
		</main>
	</div>
</div>
