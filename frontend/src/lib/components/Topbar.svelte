<script lang="ts">
	import { goto } from '$app/navigation';
	import {
		ChevronDown,
		ExternalLink,
		LayoutDashboard,
		LogOut,
		Menu,
		Moon,
		Shield,
		User
	} from 'lucide-svelte';
	import { session } from '$lib/stores/session.svelte';
	import { resolveAssetUrl } from '$lib/utils/assets';
	import SearchInput from './SearchInput.svelte';
	import * as Avatar from '$lib/components/ui/avatar';
	import * as DropdownMenu from '$lib/components/ui/dropdown-menu';
	import { toast } from '$lib/components/ui/sonner';

	interface Props {
		onOpenSidebar: () => void;
		searchPlaceholder?: string;
		onSearch?: (query: string) => void;
	}

	let {
		onOpenSidebar,
		searchPlaceholder = 'Cari endpoint, changelog, atau panduan...',
		onSearch
	}: Props = $props();

	let searchQuery = $state('');
	let searchInputEl = $state<HTMLInputElement | null>(null);

	function handleGlobalKeydown(e: KeyboardEvent) {
		if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
			e.preventDefault();
			searchInputEl?.focus();
		}
	}

	function handleSearchSubmit(val: string) {
		const trimmed = val.trim();
		if (onSearch) {
			onSearch(trimmed);
			return;
		}
		if (trimmed) {
			goto(`/endpoints?q=${encodeURIComponent(trimmed)}`);
		} else {
			goto('/endpoints');
		}
	}

	function toggleContrast() {
		document.body.classList.toggle('theme-crimson-bright');
	}

	async function handleLogout() {
		await session.logout();
		toast.success('Anda telah keluar dari sesi.');
		await goto('/login');
	}

	const userInitials = $derived.by(() => {
		const name = session.user?.display_name || session.user?.username || 'DX';
		return name.slice(0, 2).toUpperCase();
	});
</script>

<svelte:window onkeydown={handleGlobalKeydown} />

<header
	class="sticky top-0 z-20 flex h-16 w-full items-center justify-between gap-3 border-b border-[#ff2b5e]/18 bg-[#11050a]/88 px-4 backdrop-blur-md sm:px-6"
>
	<!-- Left: Hamburger (<1024px) + Quick Search -->
	<div class="flex min-w-0 flex-1 items-center gap-3">
		<button
			type="button"
			onclick={onOpenSidebar}
			aria-label="Buka sidebar navigasi"
			class="inline-flex size-9 shrink-0 cursor-pointer items-center justify-center rounded-lg border border-[#ff2b5e]/30 bg-[#1a0a11] text-white transition-colors hover:border-[#ff2b5e] lg:hidden"
		>
			<Menu class="size-5" />
		</button>

		<div class="w-full max-w-md">
			<SearchInput
				bind:value={searchQuery}
				bind:inputRef={searchInputEl}
				placeholder={searchPlaceholder}
				shortcutHint="Ctrl+K"
				onSubmit={handleSearchSubmit}
			/>
		</div>
	</div>

	<!-- Right: Quick links, contrast toggle, User dropdown -->
	<div class="flex shrink-0 items-center gap-2 sm:gap-2.5">
		<a
			href="/"
			class="hidden items-center gap-1.5 rounded-lg border border-white/10 bg-white/5 px-3 py-1.5 text-xs font-medium text-[#d6c0c9] transition-colors hover:border-[#ff2b5e]/40 hover:text-white md:inline-flex"
		>
			<span>Beranda</span>
			<ExternalLink class="size-3 opacity-75" />
		</a>

		<button
			type="button"
			onclick={toggleContrast}
			title="Ganti kontras tema"
			aria-label="Ganti kontras tema"
			class="inline-flex size-9 cursor-pointer items-center justify-center rounded-full border border-[#ff2b5e]/24 bg-[#1a0a11] text-[#e4cfd7] transition-colors hover:border-[#ff2b5e] hover:text-white"
		>
			<Moon class="size-4" />
		</button>

		{#if session.user}
			<DropdownMenu.Root>
				<DropdownMenu.Trigger
					class="inline-flex cursor-pointer items-center gap-2 rounded-full border border-[#ff2b5e]/35 bg-[#1a0a11] py-1 pr-2.5 pl-1 transition-colors hover:border-[#ff2b5e] outline-none"
				>
					<Avatar.Root class="size-7">
						<Avatar.Image
							src={resolveAssetUrl(session.user.avatar_url)}
							alt={session.user.display_name}
						/>
						<Avatar.Fallback>{userInitials}</Avatar.Fallback>
					</Avatar.Root>
					<div class="hidden text-left sm:block">
						<p class="max-w-[110px] truncate text-xs font-bold leading-tight text-white">
							{session.user.display_name || session.user.username}
						</p>
						<p class="text-[10px] leading-tight text-[#9b808b]">
							{session.isAdmin ? 'Administrator' : 'Developer'}
						</p>
					</div>
					<ChevronDown class="hidden size-3.5 text-[#9b808b] sm:block" />
				</DropdownMenu.Trigger>
				<DropdownMenu.Content align="end" class="w-52">
					<DropdownMenu.Label>
						<p class="truncate text-xs font-bold text-white">
							{session.user.display_name || session.user.username}
						</p>
						<p class="truncate text-[11px] font-normal text-[#9b808b]">
							{session.user.email}
						</p>
					</DropdownMenu.Label>
					<DropdownMenu.Separator />
					<DropdownMenu.Item onSelect={() => goto('/profile')}>
						<User class="size-4 text-[#ff2b5e]" />
						<span>Profil Saya</span>
					</DropdownMenu.Item>
					<DropdownMenu.Item onSelect={() => goto('/docs')}>
						<LayoutDashboard class="size-4 text-[#ff2b5e]" />
						<span>Dashboard</span>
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
		{/if}
	</div>
</header>
