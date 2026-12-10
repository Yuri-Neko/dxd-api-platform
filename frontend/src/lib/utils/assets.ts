/**
 * Normalize asset paths stored in SQLite (which use `/assets/<file>.png`) or
 * static frontend references (`/images/<file>.png`) so images load reliably in
 * both Vite dev mode (where `/images` is served from `static/images` and
 * `/assets` is proxied to Axum) and production builds served by Axum.
 */
export function resolveAssetUrl(url: string | null | undefined, fallback = '/images/avatar-user.png'): string {
	if (!url || !url.trim()) return fallback;
	const trimmed = url.trim();

	if (trimmed.startsWith('http://') || trimmed.startsWith('https://') || trimmed.startsWith('data:')) {
		return trimmed;
	}
	if (trimmed.startsWith('/images/')) {
		return trimmed;
	}
	if (trimmed.startsWith('/assets/')) {
		// Map DB `/assets/<file>` cleanly to `/images/<file>` so static assets render
		// even if the backend isn't running or when served from SvelteKit static dir.
		return `/images/${trimmed.slice('/assets/'.length)}`;
	}
	if (trimmed.startsWith('/')) {
		return trimmed;
	}
	return `/images/${trimmed}`;
}
