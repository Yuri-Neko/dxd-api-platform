<script lang="ts">
	import { onMount } from 'svelte';
	import {
		CheckCircle2,
		Clock,
		Eye,
		Loader2,
		Pencil,
		Plus,
		RefreshCw,
		ShieldAlert,
		Trash2,
		Users
	} from 'lucide-svelte';
	import { adminApi, ApiError, resolveAssetUrl } from '$lib/api';
	import type { UserPublic } from '$lib/types/api';
	import { session } from '$lib/stores/session.svelte';
	import PageHero from '$lib/components/PageHero.svelte';
	import SearchInput from '$lib/components/SearchInput.svelte';
	import StatusBadge from '$lib/components/StatusBadge.svelte';
	import Pagination from '$lib/components/Pagination.svelte';
	import LoadingState from '$lib/components/LoadingState.svelte';
	import ErrorState from '$lib/components/ErrorState.svelte';
	import EmptyState from '$lib/components/EmptyState.svelte';
	import ConfirmDialog from '$lib/components/ConfirmDialog.svelte';
	import { Button } from '$lib/components/ui/button';
	import { Input } from '$lib/components/ui/input';
	import { Label } from '$lib/components/ui/label';
	import { Badge } from '$lib/components/ui/badge';
	import * as Select from '$lib/components/ui/select';
	import * as Table from '$lib/components/ui/table';
	import * as Dialog from '$lib/components/ui/dialog';
	import * as Alert from '$lib/components/ui/alert';
	import { toast } from '$lib/components/ui/sonner';
	import { formatDateTimeId } from '$lib/utils/format';

	let users = $state<UserPublic[]>([]);
	let loading = $state(true);
	let errorMessage = $state('');

	let searchQuery = $state('');
	let roleFilter = $state('all');
	let statusFilter = $state('all');
	let currentPage = $state(1);
	const pageSize = 10;

	// Dialog states
	let detailUser = $state<UserPublic | null>(null);
	let detailOpen = $state(false);

	let createOpen = $state(false);
	let createLoading = $state(false);
	let createForm = $state({
		username: '',
		display_name: '',
		email: '',
		password: '',
		role: 'user'
	});
	let createError = $state('');

	let editOpen = $state(false);
	let editLoading = $state(false);
	let editingUser = $state<UserPublic | null>(null);
	let editForm = $state({
		display_name: '',
		role: 'user',
		status: 'active'
	});
	let editError = $state('');

	let deleteOpen = $state(false);
	let deleteLoading = $state(false);
	let deletingUser = $state<UserPublic | null>(null);

	let searchTimer: ReturnType<typeof setTimeout> | null = null;
	let hasMounted = $state(false);

	async function loadUsers(q?: string) {
		loading = true;
		errorMessage = '';
		try {
			users = await adminApi.listAdminUsers(q?.trim() || undefined);
		} catch (err) {
			errorMessage =
				err instanceof ApiError
					? err.message
					: err instanceof Error
						? err.message
						: 'Gagal memuat daftar pengguna.';
		} finally {
			loading = false;
		}
	}

	onMount(() => {
		loadUsers().finally(() => {
			hasMounted = true;
		});
		return () => {
			if (searchTimer) clearTimeout(searchTimer);
		};
	});

	// Debounced server search via GET /api/admin/users?q=
	$effect(() => {
		const q = searchQuery;
		if (!hasMounted) return;
		if (searchTimer) clearTimeout(searchTimer);
		searchTimer = setTimeout(() => {
			currentPage = 1;
			loadUsers(q);
		}, 320);
	});

	const filteredUsers = $derived.by(() => {
		const q = searchQuery.trim().toLowerCase();
		return users.filter((u) => {
			if (roleFilter !== 'all' && u.role !== roleFilter) return false;
			if (statusFilter !== 'all' && u.status !== statusFilter) return false;
			if (q) {
				const haystack = `${u.id} ${u.username} ${u.display_name} ${u.email}`.toLowerCase();
				if (!haystack.includes(q)) return false;
			}
			return true;
		});
	});

	const paginatedUsers = $derived.by(() => {
		const start = (currentPage - 1) * pageSize;
		return filteredUsers.slice(start, start + pageSize);
	});

	$effect(() => {
		const maxPage = Math.max(1, Math.ceil(filteredUsers.length / pageSize));
		if (currentPage > maxPage) {
			currentPage = maxPage;
		}
	});

	const isEditingSelf = $derived(
		Boolean(editingUser && session.user && editingUser.id === session.user.id)
	);

	function openDetail(u: UserPublic) {
		detailUser = u;
		detailOpen = true;
	}

	function openCreate() {
		createForm = { username: '', display_name: '', email: '', password: '', role: 'user' };
		createError = '';
		createOpen = true;
	}

	function openEdit(u: UserPublic) {
		editingUser = u;
		editForm = {
			display_name: u.display_name || u.username,
			role: u.role || 'user',
			status: u.status || 'active'
		};
		editError = '';
		editOpen = true;
	}

	function openDelete(u: UserPublic) {
		if (session.user && u.id === session.user.id) {
			toast.error('Anda tidak dapat menghapus akun administrator yang sedang aktif.');
			return;
		}
		deletingUser = u;
		deleteOpen = true;
	}

	async function handleCreateSubmit(e: SubmitEvent) {
		e.preventDefault();
		createError = '';
		if (createForm.username.trim().length < 3) {
			createError = 'Username minimal 3 karakter.';
			return;
		}
		if (createForm.password.length < 6) {
			createError = 'Password minimal 6 karakter.';
			return;
		}
		createLoading = true;
		try {
			await adminApi.createAdminUser({
				username: createForm.username.trim(),
				display_name: createForm.display_name.trim() || undefined,
				email: createForm.email.trim(),
				password: createForm.password,
				role: createForm.role
			});
			toast.success(`User @${createForm.username.trim()} berhasil ditambahkan.`);
			createOpen = false;
			await loadUsers(searchQuery);
		} catch (err) {
			createError = err instanceof Error ? err.message : 'Gagal menambahkan user.';
		} finally {
			createLoading = false;
		}
	}

	async function handleEditSubmit(e: SubmitEvent) {
		e.preventDefault();
		if (!editingUser) return;
		editError = '';
		editLoading = true;
		try {
			const payload = isEditingSelf
				? { display_name: editForm.display_name.trim() }
				: {
						display_name: editForm.display_name.trim(),
						role: editForm.role,
						status: editForm.status
					};
			await adminApi.updateAdminUser(editingUser.id, payload);
			toast.success(`Data user @${editingUser.username} berhasil diperbarui.`);
			editOpen = false;
			if (isEditingSelf) {
				await session.refreshSession();
			}
			await loadUsers(searchQuery);
		} catch (err) {
			editError = err instanceof Error ? err.message : 'Gagal memperbarui user.';
		} finally {
			editLoading = false;
		}
	}

	async function handleDeleteConfirm() {
		if (!deletingUser) return;
		deleteLoading = true;
		try {
			await adminApi.deleteAdminUser(deletingUser.id);
			toast.success(`User @${deletingUser.username} telah dihapus.`);
			deleteOpen = false;
			deletingUser = null;
			await loadUsers(searchQuery);
		} catch (err) {
			toast.error(err instanceof Error ? err.message : 'Gagal menghapus user.');
		} finally {
			deleteLoading = false;
		}
	}
</script>

<svelte:head>
	<title>Manajemen User — Admin High School DxD API</title>
</svelte:head>

<div class="space-y-6">
	<PageHero
		eyebrow="Admin / Pengguna"
		title="Manajemen"
		accentTitle="User"
		subtitle="Kelola akun developer dan administrator, hak akses role, serta status keaktifan pengguna."
		image="/images/admin-hero-rias.png"
	>
		{#snippet actions()}
			<Button size="sm" onclick={openCreate}>
				<Plus class="size-4" />
				Tambah User
			</Button>
			<Button variant="outline" size="sm" onclick={() => loadUsers(searchQuery)} disabled={loading}>
				<RefreshCw class="size-3.5 {loading ? 'animate-spin' : ''}" />
				Refresh
			</Button>
		{/snippet}
	</PageHero>

	<!-- Filter & Search Bar -->
	<div class="dxd-card rounded-2xl p-4">
		<div class="grid grid-cols-1 gap-3 md:grid-cols-12">
			<div class="md:col-span-6">
				<SearchInput
					bind:value={searchQuery}
					placeholder="Cari username, nama tampilan, atau email..."
					onSubmit={(val) => {
						currentPage = 1;
						loadUsers(val);
					}}
				/>
			</div>
			<div class="md:col-span-3">
				<Select.NativeSelect
					bind:value={roleFilter}
					onchange={() => (currentPage = 1)}
					aria-label="Filter Role"
				>
					<option value="all">Semua Role</option>
					<option value="admin">Administrator</option>
					<option value="user">User</option>
				</Select.NativeSelect>
			</div>
			<div class="md:col-span-3">
				<Select.NativeSelect
					bind:value={statusFilter}
					onchange={() => (currentPage = 1)}
					aria-label="Filter Status"
				>
					<option value="all">Semua Status</option>
					<option value="active">Aktif</option>
					<option value="suspended">Ditangguhkan</option>
				</Select.NativeSelect>
			</div>
		</div>
	</div>

	{#if loading && users.length === 0}
		<LoadingState variant="table" count={6} />
	{:else if errorMessage && users.length === 0}
		<ErrorState message={errorMessage} onRetry={() => loadUsers(searchQuery)} />
	{:else if filteredUsers.length === 0}
		<EmptyState
			icon={Users}
			title="Tidak Ada Pengguna Ditemukan"
			description={searchQuery || roleFilter !== 'all' || statusFilter !== 'all'
				? 'Coba ubah kata kunci pencarian atau reset filter yang aktif.'
				: 'Belum ada pengguna terdaftar di database.'}
		>
			{#snippet action()}
				{#if searchQuery || roleFilter !== 'all' || statusFilter !== 'all'}
					<Button
						variant="outline"
						size="sm"
						onclick={() => {
							searchQuery = '';
							roleFilter = 'all';
							statusFilter = 'all';
							currentPage = 1;
							loadUsers();
						}}
					>
						Reset Filter
					</Button>
				{/if}
				<Button size="sm" onclick={openCreate}>
					<Plus class="size-4" />
					Tambah User
				</Button>
			{/snippet}
		</EmptyState>
	{:else}
		<!-- Mobile Stacked Cards (< md) -->
		<div class="space-y-3 md:hidden">
			{#each paginatedUsers as u (u.id)}
				{@const isSelf = session.user?.id === u.id}
				<div class="dxd-card rounded-2xl p-4 space-y-3">
					<div class="flex items-start justify-between gap-3">
						<div class="flex min-w-0 items-center gap-3">
							<img
								src={resolveAssetUrl(u.avatar_url, '/images/avatar-user.png')}
								alt={u.display_name}
								class="size-10 shrink-0 rounded-full border border-[#ff2b5e]/45 object-cover"
							/>
							<div class="min-w-0">
								<p class="truncate text-sm font-bold text-white">
									{u.display_name}
									{#if isSelf}
										<span class="ml-1 text-[10px] font-semibold text-[#ff2b5e]">(Anda)</span>
									{/if}
								</p>
								<p class="truncate font-mono text-xs text-[#9b808b]">@{u.username} • #{u.id}</p>
							</div>
						</div>
						<StatusBadge status={u.role} />
					</div>

					<p class="truncate text-xs text-[#dac6ce]">{u.email}</p>

					<div class="flex flex-wrap items-center gap-2 text-xs">
						<StatusBadge status={u.status} dot={true} />
						<Badge variant={u.otp_verified ? 'success' : 'warning'}>
							{#if u.otp_verified}
								<CheckCircle2 class="size-3" /> OTP Terverifikasi
							{:else}
								<Clock class="size-3" /> OTP Belum
							{/if}
						</Badge>
					</div>

					<p class="text-[11px] text-[#8f727e]">
						Terakhir login: {u.last_login ? formatDateTimeId(u.last_login) : 'Belum pernah'}
					</p>

					<div class="flex flex-wrap items-center gap-2 border-t border-white/10 pt-3">
						<Button variant="outline" size="sm" onclick={() => openDetail(u)}>
							<Eye class="size-3.5" /> Detail
						</Button>
						<Button variant="secondary" size="sm" onclick={() => openEdit(u)}>
							<Pencil class="size-3.5" /> Edit
						</Button>
						<Button
							variant="ghost"
							size="sm"
							class="text-rose-300 hover:bg-rose-500/15 hover:text-rose-200"
							disabled={isSelf}
							onclick={() => openDelete(u)}
						>
							<Trash2 class="size-3.5" /> Hapus
						</Button>
					</div>
				</div>
			{/each}
		</div>

		<!-- Desktop Table (>= md) -->
		<div class="dxd-card hidden rounded-2xl p-4 md:block">
			<Table.Root>
				<Table.Header>
					<Table.Row>
						<Table.Head class="w-16">ID</Table.Head>
						<Table.Head>Pengguna</Table.Head>
						<Table.Head>Email</Table.Head>
						<Table.Head>Role</Table.Head>
						<Table.Head>Status</Table.Head>
						<Table.Head>OTP</Table.Head>
						<Table.Head>Terakhir Login</Table.Head>
						<Table.Head class="text-right">Aksi</Table.Head>
					</Table.Row>
				</Table.Header>
				<Table.Body>
					{#each paginatedUsers as u (u.id)}
						{@const isSelf = session.user?.id === u.id}
						<Table.Row>
							<Table.Cell class="font-mono text-xs text-[#9b808b]">#{u.id}</Table.Cell>
							<Table.Cell>
								<div class="flex items-center gap-2.5 min-w-0">
									<img
										src={resolveAssetUrl(u.avatar_url, '/images/avatar-user.png')}
										alt={u.display_name}
										class="size-8 shrink-0 rounded-full border border-[#ff2b5e]/40 object-cover"
									/>
									<div class="min-w-0">
										<p class="truncate text-xs font-semibold text-white">
											{u.display_name}
											{#if isSelf}
												<span class="ml-1 rounded bg-[#ff2b5e]/20 px-1.5 py-0.5 text-[10px] text-[#fda4af]">
													Anda
												</span>
											{/if}
										</p>
										<p class="truncate font-mono text-[11px] text-[#9b808b]">@{u.username}</p>
									</div>
								</div>
							</Table.Cell>
							<Table.Cell class="max-w-[200px] truncate text-xs text-[#dac6ce]" title={u.email}>
								{u.email}
							</Table.Cell>
							<Table.Cell>
								<StatusBadge status={u.role} />
							</Table.Cell>
							<Table.Cell>
								<StatusBadge status={u.status} dot={true} />
							</Table.Cell>
							<Table.Cell>
								<Badge variant={u.otp_verified ? 'success' : 'secondary'}>
									{u.otp_verified ? 'Terverifikasi' : 'Belum'}
								</Badge>
							</Table.Cell>
							<Table.Cell class="whitespace-nowrap text-xs text-[#9b808b]">
								{u.last_login ? formatDateTimeId(u.last_login) : 'Belum pernah'}
							</Table.Cell>
							<Table.Cell class="text-right">
								<div class="inline-flex items-center justify-end gap-1.5">
									<Button
										variant="ghost"
										size="icon"
										title="Detail User"
										aria-label="Detail User"
										onclick={() => openDetail(u)}
									>
										<Eye class="size-3.5" />
									</Button>
									<Button
										variant="ghost"
										size="icon"
										title="Edit User"
										aria-label="Edit User"
										onclick={() => openEdit(u)}
									>
										<Pencil class="size-3.5" />
									</Button>
									<Button
										variant="ghost"
										size="icon"
										class="text-rose-300 hover:bg-rose-500/15 hover:text-rose-200"
										disabled={isSelf}
										title={isSelf ? 'Tidak dapat menghapus akun sendiri' : 'Hapus User'}
										aria-label="Hapus User"
										onclick={() => openDelete(u)}
									>
										<Trash2 class="size-3.5" />
									</Button>
								</div>
							</Table.Cell>
						</Table.Row>
					{/each}
				</Table.Body>
			</Table.Root>
		</div>

		<Pagination
			page={currentPage}
			totalItems={filteredUsers.length}
			{pageSize}
			onPageChange={(p) => (currentPage = p)}
		/>
	{/if}
</div>

<!-- Dialog Detail User -->
<Dialog.Root bind:open={detailOpen}>
	<Dialog.Content class="max-w-lg">
		<Dialog.Header>
			<Dialog.Title>Detail Pengguna</Dialog.Title>
			<Dialog.Description>Metadata lengkap akun yang tersimpan di database.</Dialog.Description>
		</Dialog.Header>
		{#if detailUser}
			<div class="space-y-4">
				<div class="flex items-center gap-3.5 rounded-xl border border-[#ff2b5e]/25 bg-[#12050a] p-3.5">
					<img
						src={resolveAssetUrl(detailUser.avatar_url, '/images/avatar-user.png')}
						alt={detailUser.display_name}
						class="size-14 rounded-full border-2 border-[#ff2b5e]/60 object-cover"
					/>
					<div class="min-w-0 flex-1">
						<p class="truncate text-base font-bold text-white">{detailUser.display_name}</p>
						<p class="truncate font-mono text-xs text-[#9b808b]">@{detailUser.username}</p>
						<div class="mt-1.5 flex flex-wrap gap-1.5">
							<StatusBadge status={detailUser.role} />
							<StatusBadge status={detailUser.status} dot={true} />
						</div>
					</div>
				</div>

				<dl class="grid grid-cols-1 gap-2.5 text-xs sm:grid-cols-2">
					<div class="rounded-lg border border-white/10 bg-[#12050a]/70 p-3">
						<dt class="text-[#8f727e]">ID Pengguna</dt>
						<dd class="mt-0.5 font-mono font-semibold text-white">#{detailUser.id}</dd>
					</div>
					<div class="rounded-lg border border-white/10 bg-[#12050a]/70 p-3">
						<dt class="text-[#8f727e]">Verifikasi OTP</dt>
						<dd class="mt-0.5 font-semibold text-white">
							{detailUser.otp_verified ? 'Terverifikasi' : 'Belum terverifikasi'}
						</dd>
					</div>
					<div class="rounded-lg border border-white/10 bg-[#12050a]/70 p-3 sm:col-span-2">
						<dt class="text-[#8f727e]">Email</dt>
						<dd class="mt-0.5 break-all font-medium text-white">{detailUser.email}</dd>
					</div>
					<div class="rounded-lg border border-white/10 bg-[#12050a]/70 p-3">
						<dt class="text-[#8f727e]">Tanggal Dibuat</dt>
						<dd class="mt-0.5 font-medium text-white">{formatDateTimeId(detailUser.created_at)}</dd>
					</div>
					<div class="rounded-lg border border-white/10 bg-[#12050a]/70 p-3">
						<dt class="text-[#8f727e]">Terakhir Login</dt>
						<dd class="mt-0.5 font-medium text-white">
							{detailUser.last_login ? formatDateTimeId(detailUser.last_login) : 'Belum pernah'}
						</dd>
					</div>
				</dl>
			</div>
		{/if}
		<Dialog.Footer>
			<Button variant="outline" onclick={() => (detailOpen = false)}>Tutup</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog Tambah User -->
<Dialog.Root bind:open={createOpen}>
	<Dialog.Content class="max-w-md">
		<Dialog.Header>
			<Dialog.Title>Tambah User Baru</Dialog.Title>
			<Dialog.Description>Buat akun baru secara langsung oleh administrator.</Dialog.Description>
		</Dialog.Header>
		<form onsubmit={handleCreateSubmit} class="space-y-3.5">
			{#if createError}
				<div class="rounded-lg border border-rose-500/45 bg-rose-500/15 px-3 py-2 text-xs text-rose-200">
					{createError}
				</div>
			{/if}

			<div class="space-y-1.5">
				<Label for="cu-username">Username *</Label>
				<Input id="cu-username" bind:value={createForm.username} placeholder="rias_dev" required minlength={3} />
			</div>

			<div class="space-y-1.5">
				<Label for="cu-display">Nama Tampilan</Label>
				<Input id="cu-display" bind:value={createForm.display_name} placeholder="Rias Developer" />
			</div>

			<div class="space-y-1.5">
				<Label for="cu-email">Email *</Label>
				<Input id="cu-email" type="email" bind:value={createForm.email} placeholder="dev@dxd.docs" required />
			</div>

			<div class="space-y-1.5">
				<Label for="cu-password">Password * (min. 6 karakter)</Label>
				<Input
					id="cu-password"
					type="password"
					bind:value={createForm.password}
					placeholder="Minimal 6 karakter"
					required
					minlength={6}
				/>
			</div>

			<div class="space-y-1.5">
				<Label for="cu-role">Role</Label>
				<Select.NativeSelect id="cu-role" bind:value={createForm.role}>
					<option value="user">User</option>
					<option value="admin">Administrator</option>
				</Select.NativeSelect>
			</div>

			<Dialog.Footer class="pt-2">
				<Button type="button" variant="outline" onclick={() => (createOpen = false)} disabled={createLoading}>
					Batal
				</Button>
				<Button type="submit" disabled={createLoading}>
					{#if createLoading}
						<Loader2 class="size-4 animate-spin" />
					{/if}
					Simpan User
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

<!-- Dialog Edit User -->
<Dialog.Root bind:open={editOpen}>
	<Dialog.Content class="max-w-md">
		<Dialog.Header>
			<Dialog.Title>Edit Pengguna {editingUser ? `@${editingUser.username}` : ''}</Dialog.Title>
			<Dialog.Description>Perbarui nama tampilan, role akses, atau status akun.</Dialog.Description>
		</Dialog.Header>
		<form onsubmit={handleEditSubmit} class="space-y-3.5">
			{#if editError}
				<div class="rounded-lg border border-rose-500/45 bg-rose-500/15 px-3 py-2 text-xs text-rose-200">
					{editError}
				</div>
			{/if}

			{#if isEditingSelf}
				<Alert.Root variant="warning">
					<ShieldAlert class="size-4" />
					<Alert.Title>Proteksi Akun Administrator</Alert.Title>
					<Alert.Description>
						Anda tidak dapat mengubah role atau menangguhkan akun administrator yang sedang dipakai.
					</Alert.Description>
				</Alert.Root>
			{/if}

			<div class="space-y-1.5">
				<Label for="eu-display">Nama Tampilan</Label>
				<Input id="eu-display" bind:value={editForm.display_name} required />
			</div>

			<div class="space-y-1.5">
				<Label for="eu-role">Role</Label>
				<Select.NativeSelect id="eu-role" bind:value={editForm.role} disabled={isEditingSelf}>
					<option value="user">User</option>
					<option value="admin">Administrator</option>
				</Select.NativeSelect>
			</div>

			<div class="space-y-1.5">
				<Label for="eu-status">Status Akun</Label>
				<Select.NativeSelect id="eu-status" bind:value={editForm.status} disabled={isEditingSelf}>
					<option value="active">Aktif (active)</option>
					<option value="suspended">Ditangguhkan (suspended)</option>
				</Select.NativeSelect>
			</div>

			<Dialog.Footer class="pt-2">
				<Button type="button" variant="outline" onclick={() => (editOpen = false)} disabled={editLoading}>
					Batal
				</Button>
				<Button type="submit" disabled={editLoading}>
					{#if editLoading}
						<Loader2 class="size-4 animate-spin" />
					{/if}
					Simpan Perubahan
				</Button>
			</Dialog.Footer>
		</form>
	</Dialog.Content>
</Dialog.Root>

<!-- Confirm Delete User -->
<ConfirmDialog
	bind:open={deleteOpen}
	title="Hapus Pengguna?"
	description={deletingUser
		? `Akun @${deletingUser.username} (${deletingUser.email}) beserta sesi dan API Key terkait akan dihapus permanen.`
		: ''}
	confirmLabel="Hapus User"
	destructive={true}
	loading={deleteLoading}
	onConfirm={handleDeleteConfirm}
/>
