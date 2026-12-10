<script lang="ts">
	import { Toaster as Sonner, type ToasterProps } from 'svelte-sonner';

	let {
		theme = 'dark',
		position = 'bottom-right',
		richColors = true,
		closeButton = true,
		...restProps
	}: ToasterProps = $props();
</script>

<Sonner
	{theme}
	{position}
	{richColors}
	{closeButton}
	toastOptions={{
		classes: {
			toast:
				'group border border-[#ff2b5e]/45 bg-[#16080e]/95 text-white shadow-[0_10px_30px_rgba(0,0,0,0.65)] backdrop-blur-md',
			description: 'text-[#c9b0ba]',
			actionButton: 'bg-[#ff2b5e] text-white',
			cancelButton: 'bg-[#25101a] text-[#dac6ce]'
		}
	}}
	{...restProps}
/>
