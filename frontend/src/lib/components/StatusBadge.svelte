<script lang="ts">
	import { cn } from '$lib/utils/cn';
	import { httpStatusClass } from '$lib/utils/format';

	interface Props {
		status: string | number;
		label?: string;
		dot?: boolean;
		class?: string;
	}

	let { status, label, dot = false, class: className }: Props = $props();

	const isNumeric = $derived(typeof status === 'number' || /^\d{3}$/.test(String(status)));

	const resolved = $derived.by(() => {
		if (isNumeric) {
			const code = Number(status);
			return {
				text: label ?? String(code),
				cls: httpStatusClass(code),
				dotCls: code >= 200 && code < 300 ? 'bg-emerald-400' : code >= 400 && code < 500 ? 'bg-amber-400' : 'bg-rose-400'
			};
		}

		const key = String(status).trim().toLowerCase();
		switch (key) {
			case 'active':
			case 'aktif':
			case 'online':
			case 'published':
			case 'ok':
				return {
					text:
						label ??
						(key === 'published'
							? 'Published'
							: key === 'online'
								? 'Online'
								: 'Aktif'),
					cls: 'bg-emerald-500/15 text-emerald-400 border-emerald-500/35',
					dotCls: 'bg-emerald-400 shadow-[0_0_8px_#22c55e]'
				};
			case 'draft':
			case 'maintenance':
			case 'pending':
				return {
					text:
						label ??
						(key === 'draft'
							? 'Draft'
							: key === 'maintenance'
								? 'Maintenance'
								: 'Menunggu'),
					cls: 'bg-amber-500/15 text-amber-300 border-amber-500/35',
					dotCls: 'bg-amber-400'
				};
			case 'deprecated':
			case 'suspended':
			case 'revoked':
			case 'offline':
			case 'nonaktif':
			case 'error':
				return {
					text:
						label ??
						(key === 'deprecated'
							? 'Deprecated'
							: key === 'suspended'
								? 'Ditangguhkan'
								: key === 'offline'
									? 'Offline'
									: 'Nonaktif'),
					cls: 'bg-rose-500/20 text-rose-300 border-rose-500/40',
					dotCls: 'bg-rose-400'
				};
			case 'admin':
				return {
					text: label ?? 'Admin',
					cls: 'bg-[#ff2b5e]/20 text-[#fda4af] border-[#ff2b5e]/45',
					dotCls: 'bg-[#ff2b5e]'
				};
			case 'user':
				return {
					text: label ?? 'User',
					cls: 'bg-sky-500/15 text-sky-300 border-sky-500/35',
					dotCls: 'bg-sky-400'
				};
			default:
				return {
					text: label ?? String(status),
					cls: 'bg-white/8 text-[#dac6ce] border-white/15',
					dotCls: 'bg-[#dac6ce]'
				};
		}
	});
</script>

<span
	class={cn(
		'inline-flex shrink-0 items-center justify-center gap-1.5 rounded-full border px-2.5 py-0.5 text-[11px] font-semibold whitespace-nowrap',
		isNumeric && 'rounded-md font-mono min-w-[44px]',
		resolved.cls,
		className
	)}
>
	{#if dot}
		<span class={cn('size-1.5 rounded-full', resolved.dotCls)}></span>
	{/if}
	{resolved.text}
</span>
