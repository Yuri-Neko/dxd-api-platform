<script lang="ts">
	import { Check, KeyRound, Loader2, Save, User } from 'lucide-svelte';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Alert from '$lib/components/ui/alert';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Separator } from '$lib/components/ui/separator';
	import { toast } from '$lib/components/ui/sonner';
	import { ApiError, profileApi, resolveAssetUrl } from '$lib/api';
	import { session } from '$lib/stores/session.svelte';
	import type { UpdateProfilePayload, UserPublic } from '$lib/types/api';

	interface Props {
		open: boolean;
		user: UserPublic;
		onSaved?: () => void | Promise<void>;
	}

	let { open = $bindable(false), user, onSaved }: Props = $props();

	const AVATAR_OPTIONS = [
		{ label: 'Rias Gremory', src: '/images/avatar-rias.png' },
		{ label: 'Developer Default', src: '/images/avatar-user.png' },
		{ label: 'Rias Cover', src: '/images/cover-rias.png' },
		{ label: 'Akeno Himejima', src: '/images/cover-akeno.png' },
		{ label: 'Asia Argento', src: '/images/cover-asia.png' },
		{ label: 'Koneko Toujou', src: '/images/cover-koneko.png' }
	];

	let displayName = $state('');
	let email = $state('');
	let selectedAvatar = $state('/images/avatar-user.png');
	let currentPassword = $state('');
	let newPassword = $state('');
	let submitting = $state(false);
	let formError = $state<string | null>(null);

	$effect(() => {
		if (open && user) {
			displayName = user.display_name || user.username;
			email = user.email || '';
			selectedAvatar = resolveAssetUrl(user.avatar_url, '/images/avatar-user.png');
			currentPassword = '';
			newPassword = '';
			formError = null;
		}
	});

	async function handleSubmit(e: SubmitEvent) {
		e.preventDefault();
		formError = null;

		const trimmedName = displayName.trim();
		const trimmedEmail = email.trim();

		if (!trimmedName) {
			formError = 'Nama tampilan tidak boleh kosong.';
			return;
		}
		if (!trimmedEmail) {
			formError = 'Email tidak boleh kosong.';
			return;
		}
		if (newPassword && newPassword.length < 6) {
			formError = 'Password baru minimal harus 6 karakter.';
			return;
		}
		if (newPassword && !currentPassword) {
			formError = 'Masukkan password saat ini untuk mengganti password.';
			return;
		}

		submitting = true;
		try {
			const payload: UpdateProfilePayload = {
				display_name: trimmedName,
				email: trimmedEmail,
				avatar_url: selectedAvatar
			};

			if (newPassword) {
				payload.current_password = currentPassword;
				payload.new_password = newPassword;
			}

			const res = await profileApi.updateProfile(payload);
			if (!res.success) {
				formError = res.message || 'Gagal memperbarui profil.';
				return;
			}

			await session.refreshSession();
			toast.success(res.message || 'Profil berhasil diperbarui.');
			open = false;
			await onSaved?.();
		} catch (err) {
			if (err instanceof ApiError) {
				formError = err.message;
			} else {
				formError = 'Terjadi kesalahan saat menyimpan perubahan profil.';
			}
		} finally {
			submitting = false;
		}
	}
</script>

<Dialog.Root bind:open>
	<Dialog.Content class="max-h-[90vh] max-w-lg overflow-y-auto">
		<Dialog.Header>
			<Dialog.Title class="flex items-center gap-2">
				<User class="size-4 text-[#ff2b5e]" />
				<span>Edit Profil Pengguna</span>
			</Dialog.Title>
			<Dialog.Description>
				Perbarui nama tampilan, email, avatar karakter, atau ubah password akun Anda.
			</Dialog.Description>
		</Dialog.Header>

		<form onsubmit={handleSubmit} class="space-y-4">
			{#if formError}
				<Alert.Root variant="destructive">
					<Alert.Description>{formError}</Alert.Description>
				</Alert.Root>
			{/if}

			<!-- Visual Avatar Picker -->
			<div class="space-y-2">
				<Label>Pilih Avatar</Label>
				<div class="grid grid-cols-3 gap-2.5 sm:grid-cols-6">
					{#each AVATAR_OPTIONS as opt (opt.src)}
						{@const isSelected = resolveAssetUrl(selectedAvatar) === opt.src}
						<button
							type="button"
							onclick={() => (selectedAvatar = opt.src)}
							title={opt.label}
							aria-label={`Pilih avatar ${opt.label}`}
							aria-pressed={isSelected}
							class="group relative aspect-square cursor-pointer overflow-hidden rounded-xl border-2 transition-all outline-none focus-visible:ring-2 focus-visible:ring-[#ff2b5e] {isSelected
								? 'border-[#ff2b5e] shadow-[0_0_16px_rgba(255,43,94,0.45)]'
								: 'border-white/12 hover:border-[#ff2b5e]/55'}"
						>
							<img
								src={opt.src}
								alt={opt.label}
								class="h-full w-full object-cover transition-transform duration-200 group-hover:scale-105"
							/>
							{#if isSelected}
								<span
									class="absolute right-1 bottom-1 flex size-5 items-center justify-center rounded-full bg-[#ff2b5e] text-white shadow"
								>
									<Check class="size-3" />
								</span>
							{/if}
						</button>
					{/each}
				</div>
			</div>

			<div class="grid grid-cols-1 gap-3.5 sm:grid-cols-2">
				<div class="space-y-1.5">
					<Label for="edit-display-name">Nama Tampilan</Label>
					<Input
						id="edit-display-name"
						bind:value={displayName}
						placeholder="Nama tampilan Anda"
						required
						disabled={submitting}
					/>
				</div>

				<div class="space-y-1.5">
					<Label for="edit-email">Email</Label>
					<Input
						id="edit-email"
						type="email"
						bind:value={email}
						placeholder="nama@domain.com"
						required
						disabled={submitting}
					/>
				</div>
			</div>

			<Separator />

			<div class="space-y-3">
				<div class="flex items-center gap-2 text-xs font-semibold text-[#fda4af]">
					<KeyRound class="size-3.5 text-[#ff2b5e]" />
					<span>Ganti Password (Opsional)</span>
				</div>
				<p class="text-[11px] text-[#9b808b]">
					Biarkan kosong jika Anda tidak ingin mengubah password saat ini.
				</p>

				<div class="grid grid-cols-1 gap-3.5 sm:grid-cols-2">
					<div class="space-y-1.5">
						<Label for="edit-current-pw">Password Saat Ini</Label>
						<Input
							id="edit-current-pw"
							type="password"
							bind:value={currentPassword}
							placeholder="••••••••"
							autocomplete="current-password"
							disabled={submitting}
						/>
					</div>

					<div class="space-y-1.5">
						<Label for="edit-new-pw">Password Baru (min. 6)</Label>
						<Input
							id="edit-new-pw"
							type="password"
							bind:value={newPassword}
							placeholder="Minimal 6 karakter"
							minlength={6}
							autocomplete="new-password"
							disabled={submitting}
						/>
					</div>
				</div>
			</div>

			<Dialog.Footer class="pt-2">
				<Button
					type="button"
					variant="outline"
					onclick={() => (open = false)}
					disabled={submitting}
				>
					Batal
				</Button>
				<Button type="submit" disabled={submitting}>
					{#if submitting}
						<Loader2 class="size-4 animate-spin" />
						<span>Menyimpan...</span>
					{:else}
						<Save class="size-4" />
						<span>Simpan Perubahan</span>
					{/if}
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>
