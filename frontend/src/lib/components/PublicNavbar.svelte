<script lang="ts">
	import { page } from '$app/state';
	import { goto } from '$app/navigation';
	import {
		BookOpen,
		Code2,
		History,
		Home,
		LayoutDashboard,
		LogOut,
		Menu,
		Moon,
		Shield,
		User
	} from 'lucide-svelte';
	import { session } from '$lib/stores/session.svelte';
	import { resolveAssetUrl } from '$lib/utils/assets';
	import { Button } from '$lib/components/ui/button';
	import * as Sheet from '$lib/components/ui/sheet';
	import * as Avatar from '$lib/components/ui/avatar';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import { toast } from '$lib/components/ui/sonner';

	let mobileOpen = $state(false);

	const navLinks = [
		{ label: 'Beranda', href: '/', icon: Home, exact: true },
		{ label: 'Endpoint', href: '/endpoints', icon: Code2, exact: false },
		{ label: 'Changelog', href: '/changelogs', icon: History, exact: false },
		{ label: 'Docs', href: '/docs', icon: BookOpen, exact: false }
	];

	function isActive(href: string, exact: boolean): boolean {
		const path = page.url.pathname;
		if (exact) return path === href;
		return path === href || path.startsWith(href + '/');
	}

	function toggleContrast() {
		document.body.classList.toggle('theme-crimson-bright');
	}

	async function handleLogout() {
		mobileOpen = false;
		await session.logout();
		toast.success('Anda telah keluar dari sesi.');
		await goto('/');
	}

	const userInitials = $derived.by(() => {
		const name = session.user?.display_name || session.user?.username || 'U';
		return name.slice(0, 2).toUpperCase();
	});
</script>

<header
	class="sticky top-0 z-40 h-16 w-full border-b border-[#ff2b5e]/18 bg-[#0f050a]/85 backdrop-blur-md sm:h-[70px]"
>
	<div class="mx-auto flex h-full max-w-7xl items-center justify-between gap-3 px-4 sm:px-6 lg:px-8">
		<!-- Brand Logo -->
		<a href="/" class="flex shrink-0 items-center gap-2.5">
			<img
				src="/images/logo.png"
				alt="High School DxD Web API"
				class="h-11 w-auto drop-shadow-[0_4px_12px_rgba(255,43,94,0.35)] sm:h-12"
			/>
		</a>

		<!-- Desktop Navigation -->
		<nav class="hidden items-center gap-1.5 lg:flex" aria-label="Navigasi Utama">
			{#each navLinks as link (link.href)}
				{@const active = isActive(link.href, link.exact)}
				<a
					href={link.href}
					class="inline-flex items-center gap-2 rounded-lg px-3.5 py-2 text-sm font-medium transition-all {active
						? 'dxd-nav-pill-active font-semibold'
						: 'border border-transparent text-[#d6c0c9] hover:bg-[#ff2b5e]/12 hover:text-white'}"
				>
					<link.icon class="size-4 opacity-90" />
					<span>{link.label}</span>
				</a>
			{/each}
		</nav>

		<!-- Desktop Right Actions -->
		<div class="hidden items-center gap-2.5 lg:flex">
			<button
				type="button"
				onclick={toggleContrast}
				title="Ganti kontras tema"
				aria-label="Ganti kontras tema"
				class="inline-flex size-9 cursor-pointer items-center justify-center rounded-full border border-[#ff2b5e]/25 bg-[#1a0a11]/90 text-[#e4cfd7] transition-colors hover:border-[#ff2b5e] hover:text-white"
			>
				<Moon class="size-4" />
			</button>

			{#if session.isAuthenticated && session.user}
				{#if session.isAdmin}
					<Button href="/admin" variant="outline" size="sm">
						<Shield class="size-3.5 text-[#ff2b5e]" />
						Admin
					</Button>
				{/if}

				<Button href="/docs" variant="default" size="sm">
					<LayoutDashboard class="size-3.5" />
					Dashboard
				</Button>

				<DropdownMenu.Root>
					<DropdownMenu.Trigger
						class="inline-flex cursor-pointer items-center gap-2 rounded-full border border-[#ff2b5e]/35 bg-[#190910] py-1 pr-3 pl-1 text-left transition-colors hover:border-[#ff2b5e] outline-none"
					>
						<Avatar.Root class="size-7">
							<Avatar.Image
								src={resolveAssetUrl(session.user.avatar_url)}
								alt={session.user.display_name}
							/>
							<Avatar.Fallback>{userInitials}</Avatar.Fallback>
						</Avatar.Root>
						<span class="max-w-[110px] truncate text-xs font-semibold text-white">
							{session.user.display_name || session.user.username}
						</span>
					</DropdownMenu.Trigger>
					<DropdownMenu.Content align="end" class="w-52">
						<DropdownMenu.Label>
							<p class="truncate text-xs font-bold text-white">
								{session.user.display_name || session.user.username}
							</p>
							<p class="truncate text-[11px] font-normal text-[#9b808b]">
								@{session.user.username}
							</p>
						</DropdownMenu.Label>
						<DropdownMenu.Separator />
						<DropdownMenu.Item onSelect={() => goto('/docs')}>
							<LayoutDashboard class="size-4 text-[#ff2b5e]" />
							<span>Dashboard</span>
						</DropdownMenu.Item>
						<DropdownMenu.Item onSelect={() => goto('/profile')}>
							<User class="size-4 text-[#ff2b5e]" />
							<span>Profil Saya</span>
						</DropdownMenu.Item>
						{#if session.isAdmin}
							<DropdownMenu.Item onSelect={() => goto('/admin')}>
								<Shield class="size-4 text-[#ff2b5e]" />
								<span>Admin Panel</span>
							</DropdownMenu.Item>
						{/if}
						<DropdownMenu.Separator />
						<DropdownMenu.Item variant="destructive" onSelect={handleLogout}>
							<LogOut class="size-4" />
							<span>Keluar</span>
						</DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>
			{:else}
				<Button href="/login" variant="outline" size="sm">Masuk</Button>
				<Button href="/register" variant="default" size="sm">Daftar</Button>
			{/if}
		</div>

		<!-- Mobile / Tablet Trigger (< 1024px) -->
		<div class="flex items-center gap-2 lg:hidden">
			<button
				type="button"
				onclick={toggleContrast}
				title="Ganti kontras tema"
				aria-label="Ganti kontras tema"
				class="inline-flex size-9 cursor-pointer items-center justify-center rounded-full border border-[#ff2b5e]/25 bg-[#1a0a11]/90 text-[#e4cfd7]"
			>
				<Moon class="size-4" />
			</button>

			<Sheet.Root bind:open={mobileOpen}>
				<Sheet.Trigger
					aria-label="Buka menu navigasi"
					class="inline-flex size-9 cursor-pointer items-center justify-center rounded-lg border border-[#ff2b5e]/30 bg-[#1a0a11]/90 text-white hover:border-[#ff2b5e]"
				>
					<Menu class="size-5" />
				</Sheet.Trigger>
				<Sheet.Content side="right" class="p-0">
					<Sheet.Header>
						<Sheet.Title class="flex items-center gap-2">
							<img src="/images/logo.png" alt="DxD API" class="h-9 w-auto" />
						</Sheet.Title>
						<Sheet.Description>Navigasi High School DxD Web API</Sheet.Description>
					</Sheet.Header>

					<div class="flex flex-1 flex-col gap-1 overflow-y-auto p-4">
						{#each navLinks as link (link.href)}
							{@const active = isActive(link.href, link.exact)}
							<a
								href={link.href}
								onclick={() => (mobileOpen = false)}
								class="flex items-center gap-3 rounded-xl px-3.5 py-2.5 text-sm font-medium transition-colors {active
									? 'dxd-nav-pill-active font-semibold'
									: 'text-[#d6c0c9] hover:bg-[#ff2b5e]/12 hover:text-white'}"
							>
								<link.icon class="size-4" />
								<span>{link.label}</span>
							</a>
						{/each}

						{#if session.isAuthenticated && session.user}
							<div class="my-3 h-px bg-[#ff2b5e]/18"></div>
							<div class="mb-2 flex items-center gap-3 rounded-xl border border-[#ff2b5e]/22 bg-[#1c0a12] p-3">
								<Avatar.Root class="size-9">
									<Avatar.Image
										src={resolveAssetUrl(session.user.avatar_url)}
										alt={session.user.display_name}
									/>
									<Avatar.Fallback>{userInitials}</Avatar.Fallback>
								</Avatar.Root>
								<div class="min-w-0">
									<p class="truncate text-sm font-bold text-white">
										{session.user.display_name || session.user.username}
									</p>
									<p class="truncate text-xs text-[#9b808b]">@{session.user.username}</p>
								</div>
							</div>

							<a
								href="/profile"
								onclick={() => (mobileOpen = false)}
								class="flex items-center gap-3 rounded-xl px-3.5 py-2.5 text-sm font-medium text-[#d6c0c9] hover:bg-[#ff2b5e]/12 hover:text-white"
							>
								<User class="size-4 text-[#ff2b5e]" />
								<span>Profil Saya</span>
							</a>

							{#if session.isAdmin}
								<a
									href="/admin"
									onclick={() => (mobileOpen = false)}
									class="flex items-center gap-3 rounded-xl px-3.5 py-2.5 text-sm font-medium text-[#d6c0c9] hover:bg-[#ff2b5e]/12 hover:text-white"
								>
									<Shield class="size-4 text-[#ff2b5e]" />
									<span>Admin Panel</span>
								</a>
							{/if}
						{/if}
					</div>

					<Sheet.Footer>
						{#if session.isAuthenticated}
							<Button variant="destructive" class="w-full" onclick={handleLogout}>
								<LogOut class="size-4" />
								Keluar
							</Button>
						{:else}
							<Button
								href="/login"
								variant="outline"
								class="w-full"
								onclick={() => (mobileOpen = false)}
							>
								Masuk
							</Button>
							<Button
								href="/register"
								variant="default"
								class="w-full"
								onclick={() => (mobileOpen = false)}
							>
								Daftar Gratis
							</Button>
						{/if}
					</Sheet.Footer>
				</Sheet.Content>
			</Sheet.Root>
		</div>
	</div>
</header>
