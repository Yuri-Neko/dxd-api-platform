import { apiFetch } from './client';
import type { StatsResponse } from '$lib/types/api';

export async function getStats(): Promise<StatsResponse> {
	return apiFetch<StatsResponse>('/api/stats');
}

export async function getHealth(): Promise<StatsResponse> {
	return apiFetch<StatsResponse>('/health');
}
