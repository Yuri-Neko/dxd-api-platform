<script lang="ts">
	import { Plus, Trash2 } from 'lucide-svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import * as Select from '$lib/components/ui/select';
	import type { EndpointParamDoc, ParamLocation } from '$lib/types/api';

	interface Props {
		items: EndpointParamDoc[];
		mode: 'params' | 'headers';
		title: string;
		emptyHint?: string;
	}

	let {
		items = $bindable<EndpointParamDoc[]>([]),
		mode,
		title,
		emptyHint = 'Belum ada item ditambahkan.'
	}: Props = $props();

	function addItem() {
		const defaultIn: ParamLocation = mode === 'headers' ? 'header' : 'query';
		items = [
			...items,
			{
				name: '',
				in: defaultIn,
				type: 'string',
				required: false,
				description: ''
			}
		];
	}

	function removeItem(index: number) {
		items = items.filter((_, i) => i !== index);
	}
</script>

<div class="space-y-2.5 rounded-xl border border-[#ff2b5e]/20 bg-[#12050a]/80 p-3.5">
	<div class="flex flex-wrap items-center justify-between gap-2">
		<div>
			<p class="text-xs font-semibold text-[#f3e4ea]">{title}</p>
			<p class="text-[11px] text-[#8f727e]">
				{mode === 'headers'
					? 'Header HTTP yang diterima endpoint ini.'
					: 'Parameter query (?q=) atau path ({id}).'}
			</p>
		</div>
		<Button type="button" variant="outline" size="sm" onclick={addItem}>
			<Plus class="size-3.5" />
			Tambah {mode === 'headers' ? 'Header' : 'Parameter'}
		</Button>
	</div>

	{#if items.length === 0}
		<p class="rounded-lg border border-dashed border-white/10 py-3 text-center text-xs text-[#8f727e]">
			{emptyHint}
		</p>
	{:else}
		<div class="space-y-2.5">
			{#each items as item, idx (idx)}
				<div class="grid grid-cols-1 gap-2 rounded-lg border border-white/10 bg-[#190810]/85 p-2.5 sm:grid-cols-12">
					<div class="sm:col-span-3">
						<Input
							bind:value={item.name}
							placeholder={mode === 'headers' ? 'Authorization' : 'q / id'}
							class="h-8 text-xs font-mono"
							aria-label="Nama parameter"
						/>
					</div>

					<div class="sm:col-span-2">
						{#if mode === 'headers'}
							<div class="flex h-8 items-center rounded-lg border border-white/10 bg-[#12050a] px-2.5 font-mono text-[11px] text-[#9b808b]">
								header
							</div>
						{:else}
							<Select.NativeSelect bind:value={item.in} class="h-8 py-1 text-xs" aria-label="Lokasi parameter">
								<option value="query">query</option>
								<option value="path">path</option>
							</Select.NativeSelect>
						{/if}
					</div>

					<div class="sm:col-span-2">
						<Select.NativeSelect bind:value={item.type} class="h-8 py-1 text-xs" aria-label="Tipe data">
							<option value="string">string</option>
							<option value="integer">integer</option>
							<option value="number">number</option>
							<option value="boolean">boolean</option>
						</Select.NativeSelect>
					</div>

					<div class="sm:col-span-3">
						<Input
							bind:value={item.description}
							placeholder="Deskripsi singkat..."
							class="h-8 text-xs"
							aria-label="Deskripsi parameter"
						/>
					</div>

					<div class="flex items-center justify-between gap-2 sm:col-span-2 sm:justify-end">
						<label class="inline-flex cursor-pointer items-center gap-1.5 text-[11px] text-[#dac6ce]">
							<input
								type="checkbox"
								bind:checked={item.required}
								class="size-3.5 rounded accent-[#ff2b5e]"
							/>
							Wajib
						</label>
						<button
							type="button"
							onclick={() => removeItem(idx)}
							aria-label="Hapus item"
							class="inline-flex size-7 cursor-pointer items-center justify-center rounded-md border border-rose-500/25 bg-rose-500/10 text-rose-300 transition-colors hover:border-rose-500/50 hover:bg-rose-500/20"
						>
							<Trash2 class="size-3.5" />
						</button>
					</div>
				</div>
			{/each}
		</div>
	{/if}
</div>
