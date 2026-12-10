import { apiFetch, assertSuccess, unwrap } from './client';
import type { ApiEnvelope, ApiKeyRecord, CreateApiKeyPayload } from '$lib/types/api';

export async function listKeys(): Promise<ApiKeyRecord[]> {
	const res = await apiFetch<ApiEnvelope<ApiKeyRecord[]>>('/api/keys');
	return unwrap(res, 'Gagal memuat daftar API Key.');
}

export async function createKey(payload: CreateApiKeyPayload): Promise<ApiKeyRecord> {
	const res = await apiFetch<ApiEnvelope<ApiKeyRecord>>('/api/keys', {
		method: 'POST',
		body: payload
	});
	return unwrap(res, 'Gagal membuat API Key baru.');
}

export async function deleteKey(id: number): Promise<void> {
	const res = await apiFetch<ApiEnvelope>(`/api/keys/${id}`, {
		method: 'DELETE'
	});
	assertSuccess(res, 'Gagal menghapus API Key.');
}
