<script lang="ts">
	import { Bold, Code, Heading2, Heading3, Italic, List, SquareCode } from 'lucide-svelte';

	interface Props {
		value: string;
		textareaEl: HTMLTextAreaElement | null;
	}

	let { value = $bindable(''), textareaEl }: Props = $props();

	function wrapSelection(before: string, after: string, placeholder: string) {
		if (!textareaEl) {
			value = `${value}${before}${placeholder}${after}`;
			return;
		}
		const start = textareaEl.selectionStart ?? value.length;
		const end = textareaEl.selectionEnd ?? value.length;
		const selected = value.slice(start, end) || placeholder;
		value = value.slice(0, start) + before + selected + after + value.slice(end);

		const cursorStart = start + before.length;
		const cursorEnd = cursorStart + selected.length;
		requestAnimationFrame(() => {
			textareaEl?.focus();
			textareaEl?.setSelectionRange(cursorStart, cursorEnd);
		});
	}

	function insertLinePrefix(prefix: string, placeholder: string) {
		if (!textareaEl) {
			value = `${value}${value.endsWith('\n') || !value ? '' : '\n'}${prefix}${placeholder}`;
			return;
		}
		const start = textareaEl.selectionStart ?? value.length;
		const end = textareaEl.selectionEnd ?? value.length;
		const selected = value.slice(start, end) || placeholder;
		const needsLeadingNewline = start > 0 && value[start - 1] !== '\n';
		const insertion = `${needsLeadingNewline ? '\n' : ''}${prefix}${selected}`;
		value = value.slice(0, start) + insertion + value.slice(end);

		const nextPos = start + insertion.length;
		requestAnimationFrame(() => {
			textareaEl?.focus();
			textareaEl?.setSelectionRange(nextPos, nextPos);
		});
	}
</script>

<div
	class="flex flex-wrap items-center gap-1 rounded-t-lg border border-b-0 border-white/12 bg-[#14060c] px-2 py-1.5"
>
	<button
		type="button"
		title="Tebal (Bold)"
		onclick={() => wrapSelection('**', '**', 'teks tebal')}
		class="inline-flex h-7 cursor-pointer items-center justify-center rounded px-2 text-xs font-bold text-[#c7aeb8] transition-colors hover:bg-[#ff2b5e]/18 hover:text-white"
	>
		<Bold class="size-3.5" />
	</button>
	<button
		type="button"
		title="Miring (Italic)"
		onclick={() => wrapSelection('*', '*', 'teks miring')}
		class="inline-flex h-7 cursor-pointer items-center justify-center rounded px-2 text-xs text-[#c7aeb8] transition-colors hover:bg-[#ff2b5e]/18 hover:text-white"
	>
		<Italic class="size-3.5" />
	</button>
	<button
		type="button"
		title="Inline Code"
		onclick={() => wrapSelection('`', '`', 'kode')}
		class="inline-flex h-7 cursor-pointer items-center justify-center rounded px-2 text-xs text-[#c7aeb8] transition-colors hover:bg-[#ff2b5e]/18 hover:text-white"
	>
		<Code class="size-3.5" />
	</button>
	<span class="mx-1 h-4 w-px bg-white/10"></span>
	<button
		type="button"
		title="Heading 2"
		onclick={() => insertLinePrefix('## ', 'Judul Bagian')}
		class="inline-flex h-7 cursor-pointer items-center justify-center rounded px-2 text-xs font-semibold text-[#c7aeb8] transition-colors hover:bg-[#ff2b5e]/18 hover:text-white"
	>
		<Heading2 class="size-3.5" />
	</button>
	<button
		type="button"
		title="Heading 3"
		onclick={() => insertLinePrefix('### ', 'Sub Bagian')}
		class="inline-flex h-7 cursor-pointer items-center justify-center rounded px-2 text-xs font-semibold text-[#c7aeb8] transition-colors hover:bg-[#ff2b5e]/18 hover:text-white"
	>
		<Heading3 class="size-3.5" />
	</button>
	<button
		type="button"
		title="Daftar Poin"
		onclick={() => insertLinePrefix('- ', 'Poin perubahan')}
		class="inline-flex h-7 cursor-pointer items-center justify-center rounded px-2 text-xs text-[#c7aeb8] transition-colors hover:bg-[#ff2b5e]/18 hover:text-white"
	>
		<List class="size-3.5" />
	</button>
	<button
		type="button"
		title="Blok Kode"
		onclick={() => wrapSelection('\n```json\n', '\n```\n', '{\n  "success": true\n}')}
		class="inline-flex h-7 cursor-pointer items-center justify-center rounded px-2 text-xs text-[#c7aeb8] transition-colors hover:bg-[#ff2b5e]/18 hover:text-white"
	>
		<SquareCode class="size-3.5" />
	</button>
</div>
