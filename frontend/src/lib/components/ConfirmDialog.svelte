<script lang="ts">
	import * as Dialog from '$lib/components/ui/dialog';
	import { Button } from '$lib/components/ui/button';
	import { Loader2 } from 'lucide-svelte';

	interface Props {
		open: boolean;
		title: string;
		description?: string;
		confirmLabel?: string;
		cancelLabel?: string;
		destructive?: boolean;
		loading?: boolean;
		onConfirm: () => void | Promise<void>;
		onCancel?: () => void;
	}

	let {
		open = $bindable(false),
		title,
		description,
		confirmLabel = 'Konfirmasi',
		cancelLabel = 'Batal',
		destructive = false,
		loading = false,
		onConfirm,
		onCancel
	}: Props = $props();

	function handleCancel() {
		if (loading) return;
		open = false;
		onCancel?.();
	}

	async function handleConfirm() {
		await onConfirm();
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="max-w-md">
		<Dialog.Header>
			<Dialog.Title>{title}</Dialog.Title>
			{#if description}
				<Dialog.Description>{description}</Dialog.Description>
			{/if}
		</Dialog.Header>
		<Dialog.Footer class="mt-2">
			<Button variant="outline" onclick={handleCancel} disabled={loading}>
				{cancelLabel}
			</Button>
			<Button
				variant={destructive ? 'destructive' : 'default'}
				onclick={handleConfirm}
				disabled={loading}
			>
				{#if loading}
					<Loader2 class="size-4 animate-spin" />
				{/if}
				{confirmLabel}
			</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
