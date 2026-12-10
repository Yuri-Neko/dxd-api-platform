<script lang="ts">
	import { page } from '$app/state';
	import { ArrowLeft, Code2, Home, ShieldAlert } from 'lucide-svelte';
	import PublicLayout from '$lib/layouts/PublicLayout.svelte';
	import { Button } from '$lib/components/ui/button';

	const status = $derived(page.status || 404);
	const isNotFound = $derived(status === 404);
	const errorMessage = $derived(
		page.error?.message ||
			(isNotFound
				? 'Halaman yang Anda cari tidak tersedia atau telah dipindahkan.'
				: 'Terjadi kesalahan tak terduga saat memuat halaman ini.')
	);
</script>

<svelte:head>
	<title>{status} — High School DxD Web API</title>
</svelte:head>

<PublicLayout>
	<section class="relative flex min-h-[72vh] items-center justify-center overflow-hidden px-4 py-16">
		<img
			src="/images/magic-circle.png"
			alt=""
			aria-hidden="true"
			class="pointer-events-none absolute top-1/2 left-1/2 size-[420px] -translate-x-1/2 -translate-y-1/2 opacity-[0.08] select-none"
		/>

		<div class="dxd-card relative z-10 w-full max-w-lg rounded-2xl p-6 text-center sm:p-9">
			<div class="mx-auto mb-4 flex size-16 items-center justify-center rounded-2xl border border-[#ff2b5e]/40 bg-[#ff2b5e]/12">
				<img
					src="/images/avatar-rias.png"
					alt="Rias Gremory"
					class="size-14 rounded-xl object-cover"
				/>
			</div>

			<div
				class="mb-2 inline-flex items-center gap-1.5 rounded-full border border-[#ff2b5e]/40 bg-[#ff2b5e]/15 px-3 py-1 font-mono text-xs font-bold text-[#fda4af]"
			>
				<ShieldAlert class="size-3.5 text-[#ff2b5e]" />
				<span>ERROR {status}</span>
			</div>

			<h1 class="mt-2 text-2xl font-extrabold italic tracking-tight text-white sm:text-3xl">
				{isNotFound ? 'Halaman Tidak' : 'Terjadi'}
				<span class="text-[#ff2b5e] dxd-crimson-glow">
					{isNotFound ? 'Ditemukan' : 'Kesalahan'}
				</span>
			</h1>

			<p class="mt-3 text-sm leading-relaxed text-[#cbb4be]">
				{errorMessage}
			</p>

			<div class="mt-7 flex flex-wrap items-center justify-center gap-2.5">
				<Button href="/">
					<Home class="size-4" />
					Kembali ke Beranda
				</Button>
				<Button href="/endpoints" variant="outline">
					<Code2 class="size-4" />
					Jelajahi Endpoint
				</Button>
				<Button variant="ghost" onclick={() => history.back()}>
					<ArrowLeft class="size-4" />
					Sebelumnya
				</Button>
			</div>
		</div>
	</section>
</PublicLayout>
