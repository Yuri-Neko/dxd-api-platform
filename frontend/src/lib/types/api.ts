// Exact TypeScript contracts matching backend/src/models.rs and docs/MIGRATION_SPEC.md

export interface ApiEnvelope<T = undefined> {
	success: boolean;
	data?: T;
	message?: string;
}

// ── Health / Device Stats (GET /api/stats & GET /health) ──

export interface CpuInfo {
	model: string;
	cores: number;
	speed_mhz: number;
	load_avg: [number, number, number];
	load_avg_readable: string;
}

export interface MemoryInfo {
	total: string;
	used: string;
	available: string;
	total_bytes: number;
	used_bytes: number;
}

export interface SwapInfo {
	total: string;
	used: string;
	total_bytes: number;
}

export interface DiskInfo {
	total: string;
	free: string;
	used: string;
	total_bytes: number;
	free_bytes: number;
}

export interface ProcessInfo {
	pid: number;
	rss: string;
	uptime: string;
	rss_bytes: number;
}

export interface DeviceInfo {
	hostname: string;
	platform: string;
	arch: string;
	cpu: CpuInfo;
	memory: MemoryInfo;
	swap: SwapInfo;
	disk: DiskInfo;
	uptime: string;
	uptime_sec: number;
	rust: string;
	process: ProcessInfo;
	runner: string;
}

export interface StatsResponse {
	status: boolean;
	service: string;
	time: string;
	device: DeviceInfo;
}

export interface HardwareUsage {
	cpu_percent: number;
	ram_percent: number;
	disk_percent: number;
}

// ── Auth & Users ──

export type UserRole = 'admin' | 'user' | string;
export type UserStatus = 'active' | 'suspended' | string;

export interface UserPublic {
	id: number;
	username: string;
	display_name: string;
	email: string;
	role: UserRole;
	status: UserStatus;
	otp_verified: boolean;
	avatar_url: string;
	created_at: string;
	last_login: string | null;
}

export interface AuthConfig {
	success?: boolean;
	service_name: string;
	otp_enabled: boolean;
	smtp_configured: boolean;
	github_configured: boolean;
	github_oauth?: {
		configured: boolean;
	};
}

export interface LoginPayload {
	identifier: string;
	password: string;
	remember_me?: boolean;
}

export interface RegisterPayload {
	username: string;
	email: string;
	password: string;
	display_name?: string;
}

export interface ForgotPasswordPayload {
	email: string;
}

export interface AuthMeResponse {
	authenticated: boolean;
	user: UserPublic | null;
	api_keys: ApiKeyRecord[];
}

export interface AuthLoginResponse {
	success: boolean;
	message?: string;
	redirect?: string;
	user?: UserPublic;
}

export interface AuthRegisterResponse {
	success: boolean;
	otp_required?: boolean;
	message?: string;
	user?: UserPublic;
}

export interface GithubAuthResponse {
	success: boolean;
	configured: boolean;
	code?: string;
	message?: string;
	authorize_url?: string;
}

export interface ForgotPasswordResponse {
	success: boolean;
	smtp_configured?: boolean;
	message: string;
}

// ── API Keys ──

export interface ApiKeyRecord {
	id: number;
	user_id: number;
	username: string;
	name: string;
	key_value: string;
	status: string;
	requests_count: number;
	daily_requests_count: number;
	daily_limit: number | null;
	daily_remaining: number | null;
	daily_reset_at: string;
	is_unlimited: boolean;
	created_at: string;
	last_used_at: string | null;
}

export interface CreateApiKeyPayload {
	name: string;
}

// ── API Endpoints Catalog ──

export type HttpMethod = 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE' | string;
export type EndpointStatus = 'active' | 'deprecated' | 'maintenance' | string;
export type ParamLocation = 'query' | 'path' | 'header';

export interface EndpointParamDoc {
	name: string;
	in: ParamLocation;
	type: string;
	required: boolean;
	description: string;
}

export interface EndpointRecord {
	id: number;
	method: HttpMethod;
	path: string;
	category: string;
	summary: string;
	description: string;
	auth_required: boolean;
	status: EndpointStatus;
	request_params: EndpointParamDoc[];
	request_headers: EndpointParamDoc[];
	request_body: string;
	sample_response: string;
	updated_at: string;
}

export interface EndpointPayload {
	method: HttpMethod;
	path: string;
	category: string;
	summary: string;
	description: string;
	auth_required: boolean;
	status: EndpointStatus;
	request_params?: EndpointParamDoc[];
	request_headers?: EndpointParamDoc[];
	request_body?: string;
	sample_response: string;
}

// ── Changelogs ──

export type ChangelogStatus = 'published' | 'draft';

export const CHANGELOG_CATEGORIES = [
	'Rilis Utama',
	'Fitur Baru',
	'Peningkatan',
	'Perbaikan',
	'Keamanan',
	'Lainnya'
] as const;

export type ChangelogCategory = (typeof CHANGELOG_CATEGORIES)[number] | string;

export interface ChangelogRecord {
	id: number;
	version: string;
	title: string;
	category: ChangelogCategory;
	status: ChangelogStatus;
	release_date: string;
	summary: string;
	content_markdown: string;
	cover_image: string;
	created_by: string;
	created_at: string;
	updated_at: string;
}

export interface ChangelogPayload {
	version: string;
	title: string;
	category: ChangelogCategory;
	status?: ChangelogStatus;
	release_date: string;
	summary: string;
	content_markdown: string;
	cover_image: string;
}

// ── Docs Content ──

export interface DocArticleRecord {
	id: number;
	slug: string;
	title: string;
	category: string;
	content: string;
	version: string;
	updated_at: string;
}

export interface DocArticlePayload {
	slug: string;
	title: string;
	category: string;
	content: string;
	version: string;
}

export interface DocsOverview {
	success: boolean;
	version: string;
	service: string;
	uptime_sec: number;
	uptime_human: string;
	endpoints_count: number;
	developers_count: number;
	endpoints: EndpointRecord[];
	docs: DocArticleRecord[];
	changelogs: ChangelogRecord[];
}

// ── Logs, Activities & Admin Overview ──

export interface RequestLogRecord {
	id: number;
	timestamp: string;
	method: string;
	endpoint: string;
	username: string;
	status_code: number;
	duration_ms: number;
	bytes_sent: number;
}

export interface AdminActivityRecord {
	id: number;
	actor: string;
	action: string;
	icon_type: string;
	created_at: string;
}

export interface DailyRequestPoint {
	label: string;
	full_date: string;
	count: number;
}

export interface StatusBreakdown {
	total: number;
	ok_2xx: number;
	bad_400: number;
	unauth_401: number;
	err_500: number;
	ok_pct: number;
	bad_pct: number;
	unauth_pct: number;
	err_pct: number;
}

export interface AdminOverview {
	total_users: number;
	total_endpoints: number;
	active_api_keys: number;
	total_traffic_human: string;
	total_traffic_bytes: number;
	daily_requests: DailyRequestPoint[];
	status_breakdown: StatusBreakdown;
	server_usage: HardwareUsage;
	recent_requests: RequestLogRecord[];
	admin_activities: AdminActivityRecord[];
}

export interface AdminSettings {
	service_name: string;
	host: string;
	port: number;
	app_env?: string;
	cookie_secure?: boolean;
	cors_allowed_origins?: string[];
	database_path: string;
	frontend_dist?: string;
	otp_enabled: boolean;
	smtp: {
		configured: boolean;
		host: string;
		port: number;
		from_email: string;
	};
	github_oauth: {
		configured: boolean;
		client_id_set: boolean;
		redirect_uri: string;
	};
}

export interface AdminCreateUserPayload {
	username: string;
	email: string;
	password: string;
	display_name?: string;
	role: UserRole;
}

export interface AdminUpdateUserPayload {
	role?: UserRole;
	status?: UserStatus;
	display_name?: string;
}

// ── User Profile ──

export interface UpdateProfilePayload {
	display_name?: string;
	email?: string;
	current_password?: string;
	new_password?: string;
	avatar_url?: string;
}

export interface ProfileStatsResponse {
	user: UserPublic;
	total_requests: number;
	total_traffic_human: string;
	total_traffic_bytes: number;
	server_uptime: string;
	api_keys_count: number;
	daily_requests: DailyRequestPoint[];
	recent_activities: RequestLogRecord[];
	api_keys: ApiKeyRecord[];
}
