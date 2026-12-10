import { apiFetch, unwrap } from './client';
import type {
	ApiEnvelope,
	DocsOverview,
	EndpointParamDoc,
	EndpointRecord
} from '$lib/types/api';

export function normalizeEndpoint(raw: Partial<EndpointRecord>): EndpointRecord {
	const parseParams = (val: unknown): EndpointParamDoc[] => {
		if (Array.isArray(val)) return val as EndpointParamDoc[];
		if (typeof val === 'string' && val.trim().startsWith('[')) {
			try {
				const parsed = JSON.parse(val);
				return Array.isArray(parsed) ? (parsed as EndpointParamDoc[]) : [];
			} catch {
				return [];
			}
		}
		return [];
	};

	return {
		id: Number(raw.id ?? 0),
		method: String(raw.method ?? 'GET').toUpperCase(),
		path: String(raw.path ?? ''),
		category: String(raw.category ?? 'Umum'),
		summary: String(raw.summary ?? ''),
		description: String(raw.description ?? ''),
		auth_required: Boolean(raw.auth_required),
		status: String(raw.status ?? 'active'),
		request_params: parseParams(raw.request_params),
		request_headers: parseParams(raw.request_headers),
		request_body: typeof raw.request_body === 'string' ? raw.request_body : '',
		sample_response: typeof raw.sample_response === 'string' ? raw.sample_response : '',
		updated_at: String(raw.updated_at ?? '')
	};
}

export async function getDocsOverview(): Promise<DocsOverview> {
	const res = await apiFetch<DocsOverview>('/api/docs/overview');
	return {
		...res,
		endpoints: Array.isArray(res.endpoints) ? res.endpoints.map(normalizeEndpoint) : [],
		docs: Array.isArray(res.docs) ? res.docs : [],
		changelogs: Array.isArray(res.changelogs) ? res.changelogs : []
	};
}

export async function listEndpoints(q?: string): Promise<EndpointRecord[]> {
	const res = await apiFetch<ApiEnvelope<EndpointRecord[]>>('/api/docs/endpoints', {
		query: q ? { q } : undefined
	});
	return unwrap(res, 'Gagal memuat daftar endpoint.').map(normalizeEndpoint);
}

export async function getEndpoint(id: number | string): Promise<EndpointRecord> {
	const res = await apiFetch<ApiEnvelope<EndpointRecord>>(`/api/docs/endpoints/${id}`);
	return normalizeEndpoint(unwrap(res, 'Endpoint tidak ditemukan.'));
}
