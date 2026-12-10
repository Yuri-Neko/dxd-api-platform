<script lang="ts">
	import type { Snippet } from 'svelte';
	import PublicNavbar from '$lib/components/PublicNavbar.svelte';

	interface Props {
		children: Snippet;
	}

	let { children }: Props = $props();
</script>

<div class="dxd-surface flex min-h-screen flex-col text-white">
	<PublicNavbar />

	<main class="flex-1">
		{@render children()}
	</main>

	<footer class="mt-auto border-t border-[#ff2b5e]/16 bg-[#0d0408]/90">
		<div
			class="mx-auto flex max-w-7xl flex-col items-center justify-between gap-4 px-4 py-7 text-xs text-[#9b808b] sm:flex-row sm:px-6 lg:px-8"
		>
			<div class="flex items-center gap-3">
				<img src="/images/logo.png" alt="High School DxD" class="h-8 w-auto opacity-90" />
				<div>
					<p class="font-semibold text-[#e5d4db]">High School DxD Web API Platform</p>
					<p class="text-[11px] text-[#7c646e]">
						Dibangun dengan Rust, Axum, SQLx &amp; SvelteKit.
					</p>
				</div>
			</div>

			<nav class="flex flex-wrap items-center justify-center gap-4 text-xs" aria-label="Footer">
				<a href="/" class="transition-colors hover:text-white">Beranda</a>
				<a href="/endpoints" class="transition-colors hover:text-white">Endpoint</a>
				<a href="/changelogs" class="transition-colors hover:text-white">Changelog</a>
				<a href="/docs" class="transition-colors hover:text-white">Docs</a>
				<a href="/api/changelogs/rss" target="_blank" rel="noopener noreferrer" class="transition-colors hover:text-[#ff2b5e]">
					RSS Feed
				</a>
			</nav>
		</div>
	</footer>
</div>
