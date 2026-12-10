<script lang="ts" module>
	import type { IconComponent } from '$lib/utils/cn';

	export interface SidebarNavItem {
		label: string;
		href: string;
		icon: IconComponent;
		exact?: boolean;
		dot?: 'green' | 'crimson';
		badge?: string;
	}

	export interface SidebarNavGroup {
		label?: string;
		items: SidebarNavItem[];
	}
</script>

<script lang="ts">
	import { page } from '$app/state';
	import { LogOut } from 'lucide-svelte';
	import { session } from '$lib/stores/session.svelte';
	import { resolveAssetUrl } from '$lib/utils/assets';
	import * as Sheet from '$lib/components/ui/sheet';
	import * as Avatar from '$lib/components/ui/avatar';
	import { Button } from '$lib/components/ui/button';

	interface Props {
		groups: SidebarNavGroup[];
		variant?: 'app' | 'admin';
		mobileOpen?: boolean;
		onLogout?: () => void;
	}

	let {
		groups,
		variant = 'app',
		mobileOpen = $bindable(false),
		onLogout
	}: Props = $props();

	function isActive(item: SidebarNavItem): boolean {
		const path = page.url.pathname;
		if (item.exact) return path === item.href;
		return path === item.href || path.startsWith(item.href + '/');
	}

	const userInitials = $derived.by(() => {
		const name = session.user?.display_name || session.user?.username || 'DX';
		return name.slice(0, 2).toUpperCase();
	});
</script>

{#snippet sidebarBody(isMobile: boolean)}
	<div class="relative flex h-full flex-col overflow-hidden bg-[#15060c]">
		<!-- Subtle background crest / magic circle accent -->
		<img
			src="/images/magic-circle.png"
			alt=""
			aria-hidden="true"
			class="pointer-events-none absolute -right-14 -bottom-14 size-56 opacity-[0.07] select-none"
		/>

		<!-- Brand Logo -->
		<div
			class="flex shrink-0 items-center justify-between border-b border-[#ff2b5e]/16 py-3.5 pl-4 {isMobile
				? 'pr-12'
				: 'pr-4'}"
		>
			<a
				href="/"
				onclick={() => (mobileOpen = false)}
				class="flex items-center gap-2.5"
			>
				<img
					src="/images/logo.png"
					alt="High School DxD Web API"
					class="h-11 w-auto drop-shadow-[0_4px_12px_rgba(255,43,94,0.35)]"
				/>
			</a>
			{#if variant === 'admin'}
				<span
					class="rounded-full border border-[#ff2b5e]/40 bg-[#ff2b5e]/15 px-2 py-0.5 text-[10px] font-bold tracking-wider text-[#fda4af] uppercase"
				>
					Admin
				</span>
			{/if}
		</div>

		<!-- User Identity Card (compact) -->
		{#if session.user}
			<div class="shrink-0 border-b border-[#ff2b5e]/14 px-4 py-3">
				<div class="flex items-center gap-2.5">
					<Avatar.Root class="size-9 border-[#ff2b5e]/50">
						<Avatar.Image
							src={resolveAssetUrl(session.user.avatar_url)}
							alt={session.user.display_name}
						/>
						<Avatar.Fallback>{userInitials}</Avatar.Fallback>
					</Avatar.Root>
					<div class="min-w-0 flex-1">
						<p class="truncate text-xs font-bold text-white">
							{session.user.display_name || session.user.username}
						</p>
						<div class="mt-0.5 flex items-center gap-1.5 text-[11px] text-[#9b808b]">
							<span class="size-1.5 rounded-full bg-emerald-400 shadow-[0_0_6px_#22c55e]"></span>
							<span class="truncate">
								{session.isAdmin ? 'Administrator' : `@${session.user.username}`}
							</span>
						</div>
					</div>
				</div>
			</div>
		{/if}

		<!-- Navigation Groups -->
		<nav
			class="relative z-10 flex-1 space-y-4 overflow-y-auto px-3 py-4"
			aria-label={variant === 'admin' ? 'Navigasi Admin' : 'Navigasi Aplikasi'}
		>
			{#each groups as group, gi (gi)}
				<div class="space-y-1">
					{#if group.label}
						<p
							class="px-3 pb-1 text-[10.5px] font-bold tracking-widest text-[#7d626d] uppercase"
						>
							{group.label}
						</p>
					{/if}
					{#each group.items as item (item.href)}
						{@const active = isActive(item)}
						<a
							href={item.href}
							onclick={() => {
								if (isMobile) mobileOpen = false;
							}}
							class="flex items-center gap-2.5 rounded-xl px-3 py-2.5 text-[13px] font-medium transition-all {active
								? 'dxd-nav-pill-active font-semibold text-white'
								: 'border border-transparent text-[#cbb4be] hover:bg-[#ff2b5e]/10 hover:text-white'}"
						>
							{#if item.dot === 'green'}
								<span class="size-2 shrink-0 rounded-full bg-emerald-400 shadow-[0_0_8px_#22c55e]"
								></span>
							{:else if item.dot === 'crimson'}
								<span class="size-2 shrink-0 rounded-full bg-[#ff2b5e] shadow-[0_0_8px_#ff2b5e]"
								></span>
							{:else}
								<item.icon class="size-4 shrink-0 opacity-90" />
							{/if}
							<span class="flex-1 truncate">{item.label}</span>
							{#if item.badge}
								<span
									class="rounded-full border border-[#ff2b5e]/35 bg-[#ff2b5e]/16 px-1.5 py-0.5 text-[10px] font-bold text-[#fda4af]"
								>
									{item.badge}
								</span>
							{/if}
						</a>
					{/each}
				</div>
			{/each}
		</nav>

		<!-- Bottom Accent & Footer -->
		<div class="relative z-10 shrink-0 border-t border-[#ff2b5e]/16 p-3">
			{#if variant === 'app'}
				<div
					class="relative mb-2.5 overflow-hidden rounded-xl border border-[#ff2b5e]/22 bg-[#1c0912]/90 p-3"
				>
					<img
						src="/images/akeno-sidebar.png"
						alt="Akeno Himejima"
						class="pointer-events-none absolute -right-2 bottom-0 h-20 w-auto opacity-45 select-none"
					/>
					<div class="relative z-10 max-w-[140px]">
						<p class="text-xs font-bold text-white">High School DxD</p>
						<p class="mt-0.5 text-[11px] leading-snug text-[#a98d98]">
							RESTful Web API berbasis Rust &amp; SQLx.
						</p>
					</div>
				</div>
			{/if}

			{#if onLogout}
				<Button
					variant="outline"
					size="sm"
					class="w-full justify-center border-[#ff2b5e]/35 bg-[#200912]/80 text-[#fda4af] hover:bg-[#ff2b5e]/20 hover:text-white"
					onclick={() => {
						mobileOpen = false;
						onLogout();
					}}
				>
					<LogOut class="size-3.5" />
					Keluar
				</Button>
			{/if}
		</div>
	</div>
{/snippet}

<!-- Desktop Fixed Sidebar (>= 1024px) -->
<aside
	class="fixed inset-y-0 left-0 z-30 hidden w-[244px] border-r border-[#ff2b5e]/20 bg-[#15060c] lg:block"
>
	{@render sidebarBody(false)}
</aside>

<!-- Mobile / Tablet Drawer (< 1024px) -->
<Sheet.Root bind:open={mobileOpen}>
	<Sheet.Content side="left" class="w-[272px] p-0 lg:hidden">
		{@render sidebarBody(true)}
	</Sheet.Content>
</Sheet.Root>
