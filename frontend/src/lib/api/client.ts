import type { ApiEnvelope } from '$lib/types/api';
export { resolveAssetUrl } from '$lib/utils/assets';

export class ApiError extends Error {
	status: number;
	payload: unknown;

	constructor(status: number, message: string, payload?: unknown) {
		super(message);
		this.name = 'ApiError';
		this.status = status;
		this.payload = payload;
	}
}

export interface ApiFetchOptions extends Omit<RequestInit, 'body'> {
	body?: unknown;
	query?: Record<string, string | number | boolean | null | undefined>;
}

function buildUrl(
	path: string,
	query?: Record<string, string | number | boolean | null | undefined>
): string {
	if (!query) return path;
	const params = new URLSearchParams();
	for (const [key, val] of Object.entries(query)) {
		if (val !== undefined && val !== null && String(val).trim() !== '') {
			params.set(key, String(val));
		}
	}
	const qs = params.toString();
	if (!qs) return path;
	return path.includes('?') ? `${path}&${qs}` : `${path}?${qs}`;
}

export async function apiFetch<T>(path: string, options: ApiFetchOptions = {}): Promise<T> {
	const { body, query, headers: customHeaders, ...rest } = options;
	const url = buildUrl(path, query);

	const headers = new Headers(customHeaders);
	if (!headers.has('Accept')) {
		headers.set('Accept', 'application/json');
	}

	let serializedBody: BodyInit | undefined;
	if (body !== undefined) {
		if (
			typeof body === 'string' ||
			body instanceof FormData ||
			body instanceof Blob ||
			body instanceof URLSearchParams
		) {
			serializedBody = body;
		} else {
			if (!headers.has('Content-Type')) {
				headers.set('Content-Type', 'application/json');
			}
			serializedBody = JSON.stringify(body);
		}
	}

	let res: Response;
	try {
		res = await fetch(url, {
			...rest,
			credentials: 'include',
			headers,
			body: serializedBody
		});
	} catch (err) {
		const msg = err instanceof Error ? err.message : 'Koneksi ke server gagal.';
		throw new ApiError(0, `Gagal terhubung ke server API: ${msg}`, err);
	}

	const contentType = res.headers.get('content-type') ?? '';
	let payload: unknown = null;

	if (contentType.includes('application/json')) {
		try {
			payload = await res.json();
		} catch {
			payload = null;
		}
	} else {
		const text = await res.text();
		payload = text || null;
	}

	if (!res.ok) {
		const serverMsg =
			payload &&
			typeof payload === 'object' &&
			'message' in payload &&
			typeof (payload as { message?: unknown }).message === 'string'
				? (payload as { message: string }).message
				: `Permintaan gagal dengan status HTTP ${res.status}.`;
		throw new ApiError(res.status, serverMsg, payload);
	}

	return payload as T;
}

export function unwrap<T>(envelope: ApiEnvelope<T>, fallbackError = 'Permintaan API gagal.'): T {
	if (!envelope || envelope.success === false) {
		throw new ApiError(400, envelope?.message || fallbackError, envelope);
	}
	if (envelope.data === undefined) {
		throw new ApiError(500, envelope.message || 'Data respons tidak ditemukan.', envelope);
	}
	return envelope.data;
}

export function assertSuccess(
	envelope: ApiEnvelope<unknown>,
	fallbackError = 'Operasi gagal diproses.'
): ApiEnvelope<unknown> {
	if (!envelope || envelope.success === false) {
		throw new ApiError(400, envelope?.message || fallbackError, envelope);
	}
	return envelope;
}
