import { getMe, logout as apiLogout } from '$lib/api/auth';
import type { ApiKeyRecord, UserPublic } from '$lib/types/api';

class SessionStore {
	user = $state<UserPublic | null>(null);
	apiKeys = $state<ApiKeyRecord[]>([]);
	loading = $state<boolean>(false);
	initialized = $state<boolean>(false);

	private inflight: Promise<UserPublic | null> | null = null;

	get isAuthenticated(): boolean {
		return this.user !== null;
	}

	get isAdmin(): boolean {
		return this.user?.role === 'admin';
	}

	async loadSession(): Promise<UserPublic | null> {
		if (this.initialized) return this.user;
		if (this.inflight) return this.inflight;
		return this.refreshSession();
	}

	async refreshSession(): Promise<UserPublic | null> {
		if (this.inflight) return this.inflight;
		this.loading = true;
		this.inflight = (async () => {
			try {
				const res = await getMe();
				if (res.authenticated && res.user) {
					this.user = res.user;
					this.apiKeys = Array.isArray(res.api_keys) ? res.api_keys : [];
				} else {
					this.user = null;
					this.apiKeys = [];
				}
			} catch {
				this.user = null;
				this.apiKeys = [];
			} finally {
				this.loading = false;
				this.initialized = true;
				this.inflight = null;
			}
			return this.user;
		})();
		return this.inflight;
	}

	setUser(user: UserPublic | null): void {
		this.user = user;
		this.initialized = true;
		if (!user) {
			this.apiKeys = [];
		}
	}

	async logout(): Promise<void> {
		try {
			await apiLogout();
		} catch {
			// Clear local session state even if network request fails
		} finally {
			this.user = null;
			this.apiKeys = [];
			this.initialized = true;
		}
	}
}

export const session = new SessionStore();
