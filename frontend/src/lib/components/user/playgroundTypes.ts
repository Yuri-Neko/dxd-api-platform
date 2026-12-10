import type { EndpointRecord } from '$lib/types/api';

export interface PlaygroundParamRow {
	id: string;
	enabled: boolean;
	key: string;
	value: string;
	location: 'path' | 'query';
	type?: string;
	required?: boolean;
	description?: string;
}

export interface PlaygroundHeaderRow {
	id: string;
	enabled: boolean;
	key: string;
	value: string;
	required?: boolean;
	description?: string;
}

export interface PlaygroundResponseData {
	status: number;
	statusText: string;
	durationMs: number;
	sizeBytes: number;
	contentType: string;
	isJson: boolean;
	bodyText: string;
	headers: Array<{ key: string; value: string }>;
	finalUrl: string;
	method: string;
	timestamp: string;
}

export interface PlaygroundHistoryItem {
	id: string;
	method: string;
	path: string;
	finalUrl: string;
	status: number;
	statusText: string;
	durationMs: number;
	sizeBytes: number;
	timestamp: string;
	params: PlaygroundParamRow[];
	headers: PlaygroundHeaderRow[];
	body: string;
}

export const PLAYGROUND_HISTORY_STORAGE_KEY = 'dxd_playground_history_v1';
export const MAX_HISTORY_ITEMS = 30;

export function makeRowId(prefix = 'row'): string {
	return `${prefix}-${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
}

/**
 * Ekstrak placeholder {param} dari template path seperti /api/docs/endpoints/{id}.
 */
export function extractPathPlaceholders(path: string): string[] {
	const found: string[] = [];
	const regex = /\{([^}]+)\}/g;
	let match: RegExpExecArray | null;
	while ((match = regex.exec(path)) !== null) {
		const name = match[1].trim();
		if (name && !found.includes(name)) {
			found.push(name);
		}
	}
	return found;
}

/**
 * Bangun daftar row Params dan Headers awal berdasarkan spesifikasi EndpointRecord nyata dari SQLite.
 */
export function buildRowsFromEndpoint(endpoint: EndpointRecord): {
	params: PlaygroundParamRow[];
	headers: PlaygroundHeaderRow[];
} {
	const params: PlaygroundParamRow[] = [];
	const seenParams = new Set<string>();

	for (const p of endpoint.request_params ?? []) {
		if (p.in === 'header') continue;
		const loc: 'path' | 'query' = p.in === 'path' ? 'path' : 'query';
		seenParams.add(`${loc}:${p.name}`);
		params.push({
			id: makeRowId('param'),
			enabled: p.required || loc === 'path',
			key: p.name,
			value: '',
			location: loc,
			type: p.type,
			required: p.required,
			description: p.description
		});
	}

	// Ensure any {param} placeholder in path also appears as an editable path param
	for (const placeholder of extractPathPlaceholders(endpoint.path)) {
		if (!seenParams.has(`path:${placeholder}`)) {
			params.unshift({
				id: makeRowId('param'),
				enabled: true,
				key: placeholder,
				value: '',
				location: 'path',
				type: 'string',
				required: true,
				description: `Parameter path untuk {${placeholder}}`
			});
		}
	}

	const headers: PlaygroundHeaderRow[] = [];
	let hasAccept = false;

	for (const h of endpoint.request_headers ?? []) {
		if (h.name.toLowerCase() === 'accept') hasAccept = true;
		headers.push({
			id: makeRowId('hdr'),
			enabled: h.required,
			key: h.name,
			value: h.name.toLowerCase() === 'content-type' ? 'application/json' : '',
			required: h.required,
			description: h.description
		});
	}

	if (!hasAccept) {
		headers.unshift({
			id: makeRowId('hdr'),
			enabled: true,
			key: 'Accept',
			value: 'application/json',
			required: false,
			description: 'Format respons yang diharapkan'
		});
	}

	return { params, headers };
}

/**
 * Gabungkan path dasar + path params ({id}) + query params (?q=...) menjadi URL akhir.
 */
export function buildFinalRequestUrl(
	basePath: string,
	params: PlaygroundParamRow[]
): { url: string; missingPathParams: string[] } {
	let resolved = basePath.trim() || '/api/stats';
	const missingPathParams: string[] = [];

	// Replace enabled path params
	for (const row of params) {
		if (!row.enabled || row.location !== 'path') continue;
		const key = row.key.trim();
		if (!key) continue;
		const token = `{${key}}`;
		if (resolved.includes(token)) {
			const val = row.value.trim();
			if (val) {
				resolved = resolved.replaceAll(token, encodeURIComponent(val));
			} else {
				missingPathParams.push(key);
			}
		}
	}

	// Check if any remaining {placeholder} wasn't substituted
	for (const leftover of extractPathPlaceholders(resolved)) {
		if (!missingPathParams.includes(leftover)) {
			missingPathParams.push(leftover);
		}
	}

	// Append enabled query params
	const queryPairs: Array<[string, string]> = [];
	for (const row of params) {
		if (!row.enabled || row.location !== 'query') continue;
		const key = row.key.trim();
		if (!key) continue;
		queryPairs.push([key, row.value]);
	}

	if (queryPairs.length > 0) {
		const [pathPart, existingQs = ''] = resolved.split('?');
		const sp = new URLSearchParams(existingQs);
		for (const [k, v] of queryPairs) {
			if (v !== '') {
				sp.set(k, v);
			}
		}
		const qs = sp.toString();
		resolved = qs ? `${pathPart}?${qs}` : pathPart;
	}

	return { url: resolved, missingPathParams };
}

export function loadPlaygroundHistory(): PlaygroundHistoryItem[] {
	if (typeof window === 'undefined') return [];
	try {
		const raw = window.localStorage.getItem(PLAYGROUND_HISTORY_STORAGE_KEY);
		if (!raw) return [];
		const parsed = JSON.parse(raw);
		return Array.isArray(parsed) ? (parsed as PlaygroundHistoryItem[]) : [];
	} catch {
		return [];
	}
}

export function savePlaygroundHistory(items: PlaygroundHistoryItem[]): void {
	if (typeof window === 'undefined') return;
	try {
		window.localStorage.setItem(
			PLAYGROUND_HISTORY_STORAGE_KEY,
			JSON.stringify(items.slice(0, MAX_HISTORY_ITEMS))
		);
	} catch {
		// Ignore quota or storage restriction errors
	}
}
