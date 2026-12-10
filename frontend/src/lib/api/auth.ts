import { apiFetch, ApiError } from './client';
import type {
	ApiEnvelope,
	AuthConfig,
	AuthLoginResponse,
	AuthMeResponse,
	AuthRegisterResponse,
	ForgotPasswordPayload,
	ForgotPasswordResponse,
	GithubAuthResponse,
	LoginPayload,
	RegisterPayload
} from '$lib/types/api';

export async function getAuthConfig(): Promise<AuthConfig> {
	const raw = await apiFetch<AuthConfig>('/api/auth/config');
	const githubConfigured = Boolean(raw.github_oauth?.configured ?? raw.github_configured);
	return {
		...raw,
		github_configured: githubConfigured,
		github_oauth: {
			configured: githubConfigured
		}
	};
}

export async function getMe(): Promise<AuthMeResponse> {
	return apiFetch<AuthMeResponse>('/api/auth/me');
}

export async function login(payload: LoginPayload): Promise<AuthLoginResponse> {
	const res = await apiFetch<AuthLoginResponse>('/api/auth/login', {
		method: 'POST',
		body: payload
	});
	if (!res.success) {
		throw new ApiError(401, res.message || 'Login gagal. Periksa kredensial Anda.', res);
	}
	return res;
}

export async function register(payload: RegisterPayload): Promise<AuthRegisterResponse> {
	const res = await apiFetch<AuthRegisterResponse>('/api/auth/register', {
		method: 'POST',
		body: payload
	});
	if (!res.success) {
		throw new ApiError(400, res.message || 'Registrasi gagal.', res);
	}
	return res;
}

export async function logout(): Promise<ApiEnvelope> {
	return apiFetch<ApiEnvelope>('/api/auth/logout', { method: 'POST' });
}

export async function getGithubAuth(): Promise<GithubAuthResponse> {
	try {
		return await apiFetch<GithubAuthResponse>('/api/auth/github');
	} catch (err) {
		if (err instanceof ApiError && err.payload && typeof err.payload === 'object') {
			const data = err.payload as Partial<GithubAuthResponse>;
			if (data.configured === false) {
				return {
					success: false,
					configured: false,
					code: data.code,
					message: data.message || err.message
				};
			}
		}
		throw err;
	}
}

export async function forgotPassword(
	payload: ForgotPasswordPayload
): Promise<ForgotPasswordResponse> {
	try {
		return await apiFetch<ForgotPasswordResponse>('/api/auth/forgot-password', {
			method: 'POST',
			body: payload
		});
	} catch (err) {
		if (err instanceof ApiError && err.payload && typeof err.payload === 'object') {
			const data = err.payload as Partial<ForgotPasswordResponse>;
			if (data.smtp_configured === false) {
				return {
					success: false,
					smtp_configured: false,
					message: data.message || err.message
				};
			}
		}
		throw err;
	}
}
