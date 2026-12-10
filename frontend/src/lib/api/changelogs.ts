import { apiFetch, unwrap } from './client';
import type { ApiEnvelope, ChangelogRecord } from '$lib/types/api';

export function normalizeChangelog(raw: Partial<ChangelogRecord>): ChangelogRecord {
	return {
		id: Number(raw.id ?? 0),
		version: String(raw.version ?? ''),
		title: String(raw.title ?? ''),
		category: String(raw.category ?? 'Lainnya'),
		status: raw.status === 'draft' ? 'draft' : 'published',
		release_date: String(raw.release_date ?? ''),
		summary: String(raw.summary ?? ''),
		content_markdown: String(raw.content_markdown ?? ''),
		cover_image: String(raw.cover_image ?? '/images/cover-rias.png'),
		created_by: String(raw.created_by ?? 'admin'),
		created_at: String(raw.created_at ?? ''),
		updated_at: String(raw.updated_at ?? '')
	};
}

export interface ListChangelogsParams {
	category?: string;
	q?: string;
}

export async function listChangelogs(params?: ListChangelogsParams): Promise<ChangelogRecord[]> {
	const res = await apiFetch<ApiEnvelope<ChangelogRecord[]>>('/api/changelogs', {
		query: params ? { category: params.category, q: params.q } : undefined
	});
	return unwrap(res, 'Gagal memuat daftar changelog.').map(normalizeChangelog);
}

export async function getChangelog(id: number | string): Promise<ChangelogRecord> {
	const res = await apiFetch<ApiEnvelope<ChangelogRecord>>(`/api/changelogs/${id}`);
	return normalizeChangelog(unwrap(res, 'Changelog tidak ditemukan.'));
}
