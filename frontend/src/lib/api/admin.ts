import { apiFetch, assertSuccess, unwrap } from './client';
import { normalizeEndpoint } from './docs';
import { normalizeChangelog } from './changelogs';
import type {
	AdminCreateUserPayload,
	AdminOverview,
	AdminSettings,
	AdminUpdateUserPayload,
	ApiEnvelope,
	ApiKeyRecord,
	ChangelogPayload,
	ChangelogRecord,
	DocArticlePayload,
	DocArticleRecord,
	EndpointPayload,
	EndpointRecord,
	RequestLogRecord,
	UserPublic
} from '$lib/types/api';

// ── Overview, Logs, Settings, Backup ──

export async function getAdminOverview(): Promise<AdminOverview> {
	const res = await apiFetch<ApiEnvelope<AdminOverview>>('/api/admin/overview');
	return unwrap(res, 'Gagal memuat ringkasan admin.');
}

export async function listAdminLogs(params?: {
	limit?: number;
	q?: string;
}): Promise<RequestLogRecord[]> {
	const res = await apiFetch<ApiEnvelope<RequestLogRecord[]>>('/api/admin/logs', {
		query: params ? { limit: params.limit, q: params.q } : undefined
	});
	return unwrap(res, 'Gagal memuat log permintaan.');
}

export async function getAdminSettings(): Promise<AdminSettings> {
	const res = await apiFetch<ApiEnvelope<AdminSettings>>('/api/admin/settings');
	return unwrap(res, 'Gagal memuat pengaturan server.');
}

export async function downloadAdminBackup(): Promise<Blob> {
	const res = await fetch('/api/admin/backup', {
		method: 'GET',
		credentials: 'include'
	});
	if (!res.ok) {
		throw new Error(`Gagal mengunduh backup (HTTP ${res.status}).`);
	}
	return res.blob();
}

// ── Users ──

export async function listAdminUsers(q?: string): Promise<UserPublic[]> {
	const res = await apiFetch<ApiEnvelope<UserPublic[]>>('/api/admin/users', {
		query: q ? { q } : undefined
	});
	return unwrap(res, 'Gagal memuat daftar pengguna.');
}

export async function createAdminUser(payload: AdminCreateUserPayload): Promise<UserPublic> {
	const res = await apiFetch<ApiEnvelope<UserPublic>>('/api/admin/users', {
		method: 'POST',
		body: payload
	});
	return unwrap(res, 'Gagal menambahkan pengguna baru.');
}

export async function updateAdminUser(id: number, payload: AdminUpdateUserPayload): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/admin/users/${id}`, {
		method: 'PATCH',
		body: payload
	});
	assertSuccess(res, 'Gagal memperbarui pengguna.');
}

export async function deleteAdminUser(id: number): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/admin/users/${id}`, {
		method: 'DELETE'
	});
	assertSuccess(res, 'Gagal menghapus pengguna.');
}

// ── Endpoints ──

export async function listAdminEndpoints(q?: string): Promise<EndpointRecord[]> {
	const res = await apiFetch<ApiEnvelope<EndpointRecord[]>>('/api/admin/endpoints', {
		query: q ? { q } : undefined
	});
	return unwrap(res, 'Gagal memuat katalog endpoint.').map(normalizeEndpoint);
}

export async function createAdminEndpoint(payload: EndpointPayload): Promise<EndpointRecord> {
	const res = await apiFetch<ApiEnvelope<EndpointRecord>>('/api/admin/endpoints', {
		method: 'POST',
		body: payload
	});
	return normalizeEndpoint(unwrap(res, 'Gagal menambahkan endpoint.'));
}

export async function updateAdminEndpoint(id: number, payload: EndpointPayload): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/admin/endpoints/${id}`, {
		method: 'PUT',
		body: payload
	});
	assertSuccess(res, 'Gagal memperbarui endpoint.');
}

export async function deleteAdminEndpoint(id: number): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/admin/endpoints/${id}`, {
		method: 'DELETE'
	});
	assertSuccess(res, 'Gagal menghapus endpoint.');
}

// ── API Keys ──

export async function listAdminKeys(): Promise<ApiKeyRecord[]> {
	const res = await apiFetch<ApiEnvelope<ApiKeyRecord[]>>('/api/admin/keys');
	return unwrap(res, 'Gagal memuat daftar API Key.');
}

export async function resetAdminKey(id: number): Promise<{ success: boolean; key_value: string }> {
	const res = await apiFetch<{ success: boolean; key_value: string; message?: string }>(
		`/api/admin/keys/${id}/reset`,
		{ method: 'POST' }
	);
	assertSuccess(res, 'Gagal mereset API Key.');
	return res;
}

export async function deleteAdminKey(id: number): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/admin/keys/${id}`, {
		method: 'DELETE'
	});
	assertSuccess(res, 'Gagal mencabut API Key.');
}

// ── Changelogs ──

export async function listAdminChangelogs(params?: {
	category?: string;
	q?: string;
}): Promise<ChangelogRecord[]> {
	const res = await apiFetch<ApiEnvelope<ChangelogRecord[]>>('/api/admin/changelogs', {
		query: params ? { category: params.category, q: params.q } : undefined
	});
	return unwrap(res, 'Gagal memuat daftar changelog.').map(normalizeChangelog);
}

export async function getAdminChangelog(id: number | string): Promise<ChangelogRecord> {
	const res = await apiFetch<ApiEnvelope<ChangelogRecord>>(`/api/admin/changelogs/${id}`);
	return normalizeChangelog(unwrap(res, 'Changelog tidak ditemukan.'));
}

export async function createAdminChangelog(payload: ChangelogPayload): Promise<ChangelogRecord> {
	const res = await apiFetch<ApiEnvelope<ChangelogRecord>>('/api/admin/changelogs', {
		method: 'POST',
		body: payload
	});
	return normalizeChangelog(unwrap(res, 'Gagal membuat changelog.'));
}

export async function updateAdminChangelog(id: number, payload: ChangelogPayload): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/admin/changelogs/${id}`, {
		method: 'PUT',
		body: payload
	});
	assertSuccess(res, 'Gagal memperbarui changelog.');
}

export async function deleteAdminChangelog(id: number): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/admin/changelogs/${id}`, {
		method: 'DELETE'
	});
	assertSuccess(res, 'Gagal menghapus changelog.');
}

// ── Docs Articles ──

export async function listAdminDocs(): Promise<DocArticleRecord[]> {
	const res = await apiFetch<ApiEnvelope<DocArticleRecord[]>>('/api/admin/docs');
	return unwrap(res, 'Gagal memuat artikel dokumentasi.');
}

export async function createAdminDoc(payload: DocArticlePayload): Promise<DocArticleRecord> {
	const res = await apiFetch<ApiEnvelope<DocArticleRecord>>('/api/admin/docs', {
		method: 'POST',
		body: payload
	});
	return unwrap(res, 'Gagal membuat artikel dokumentasi.');
}

export async function updateAdminDoc(id: number, payload: DocArticlePayload): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/admin/docs/${id}`, {
		method: 'PUT',
		body: payload
	});
	assertSuccess(res, 'Gagal memperbarui artikel dokumentasi.');
}

export async function deleteAdminDoc(id: number): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/admin/docs/${id}`, {
		method: 'DELETE'
	});
	assertSuccess(res, 'Gagal menghapus artikel dokumentasi.');
}
