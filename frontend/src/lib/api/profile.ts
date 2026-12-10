import { apiFetch, unwrap } from './client';
import type {
	ApiEnvelope,
	ProfileStatsResponse,
	UpdateProfilePayload,
	UserPublic
} from '$lib/types/api';

export interface UpdateProfileResponse {
	success: boolean;
	message: string;
	user?: UserPublic;
}

export async function getProfile(): Promise<ProfileStatsResponse> {
	const res = await apiFetch<ApiEnvelope<ProfileStatsResponse>>('/api/profile');
	return unwrap(res, 'Gagal memuat profil pengguna.');
}

export async function updateProfile(payload: UpdateProfilePayload): Promise<UpdateProfileResponse> {
	return apiFetch<UpdateProfileResponse>('/api/profile', {
		method: 'PATCH',
		body: payload
	});
}
