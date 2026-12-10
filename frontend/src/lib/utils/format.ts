const ID_MONTHS_SHORT = [
	'Jan',
	'Feb',
	'Mar',
	'Apr',
	'Mei',
	'Jun',
	'Jul',
	'Agu',
	'Sep',
	'Okt',
	'Nov',
	'Des'
];

const ID_MONTHS_LONG = [
	'Januari',
	'Februari',
	'Maret',
	'April',
	'Mei',
	'Juni',
	'Juli',
	'Agustus',
	'September',
	'Oktober',
	'November',
	'Desember'
];

function parseDateSafe(input: string | Date | null | undefined): Date | null {
	if (!input) return null;
	if (input instanceof Date) {
		return Number.isNaN(input.getTime()) ? null : input;
	}
	const raw = input.trim();
	if (!raw) return null;

	// Normalize SQLite "YYYY-MM-DD HH:MM:SS" into ISO UTC-safe format if no timezone present
	const normalized =
		/^\d{4}-\d{2}-\d{2} \d{2}:\d{2}:\d{2}$/.test(raw) ? raw.replace(' ', 'T') + 'Z' : raw;
	const parsed = new Date(normalized);
	if (!Number.isNaN(parsed.getTime())) return parsed;

	// Fallback YYYY-MM-DD
	const ymd = /^(\d{4})-(\d{2})-(\d{2})$/.exec(raw);
	if (ymd) {
		return new Date(Number(ymd[1]), Number(ymd[2]) - 1, Number(ymd[3]));
	}
	return null;
}

/**
 * Format tanggal ke format Indonesia, misal "10 Des 2026" atau "10 Desember 2026".
 */
export function formatDateId(
	input: string | Date | null | undefined,
	options: { longMonth?: boolean; includeTime?: boolean } = {}
): string {
	const d = parseDateSafe(input);
	if (!d) return typeof input === 'string' && input.trim() ? input : '—';

	const day = d.getDate();
	const month = (options.longMonth ? ID_MONTHS_LONG : ID_MONTHS_SHORT)[d.getMonth()];
	const year = d.getFullYear();

	if (options.includeTime) {
		const hh = String(d.getHours()).padStart(2, '0');
		const mm = String(d.getMinutes()).padStart(2, '0');
		return `${day} ${month} ${year}, ${hh}:${mm}`;
	}
	return `${day} ${month} ${year}`;
}

/**
 * Format tanggal & jam lengkap dengan detik, misal "10 Des 2026 09:42:31".
 */
export function formatDateTimeId(input: string | Date | null | undefined): string {
	const d = parseDateSafe(input);
	if (!d) return typeof input === 'string' && input.trim() ? input : '—';

	const day = String(d.getDate()).padStart(2, '0');
	const month = ID_MONTHS_SHORT[d.getMonth()];
	const year = d.getFullYear();
	const hh = String(d.getHours()).padStart(2, '0');
	const mm = String(d.getMinutes()).padStart(2, '0');
	const ss = String(d.getSeconds()).padStart(2, '0');
	return `${day} ${month} ${year} ${hh}:${mm}:${ss}`;
}

/**
 * Waktu relatif dalam Bahasa Indonesia, misal "baru saja", "5 menit yang lalu", "2 hari yang lalu".
 */
export function relativeTimeId(input: string | Date | null | undefined): string {
	const d = parseDateSafe(input);
	if (!d) return '—';

	const diffSec = Math.floor((Date.now() - d.getTime()) / 1000);
	if (diffSec < 0) return formatDateId(d);
	if (diffSec < 45) return 'baru saja';
	const diffMin = Math.floor(diffSec / 60);
	if (diffMin < 60) return `${diffMin} menit yang lalu`;
	const diffHour = Math.floor(diffMin / 60);
	if (diffHour < 24) return `${diffHour} jam yang lalu`;
	const diffDay = Math.floor(diffHour / 24);
	if (diffDay < 30) return `${diffDay} hari yang lalu`;
	const diffMonth = Math.floor(diffDay / 30);
	if (diffMonth < 12) return `${diffMonth} bulan yang lalu`;
	const diffYear = Math.floor(diffMonth / 12);
	return `${diffYear} tahun yang lalu`;
}

/**
 * Format jumlah byte ke satuan mudah dibaca (B, KB, MB, GB, TB).
 */
export function formatBytes(bytes: number | null | undefined, decimals = 1): string {
	if (bytes === null || bytes === undefined || Number.isNaN(bytes) || bytes <= 0) {
		return '0 B';
	}
	const k = 1024;
	const sizes = ['B', 'KB', 'MB', 'GB', 'TB'];
	const i = Math.min(Math.floor(Math.log(bytes) / Math.log(k)), sizes.length - 1);
	const val = bytes / Math.pow(k, i);
	return `${val.toFixed(i === 0 ? 0 : decimals)} ${sizes[i]}`;
}

/**
 * Format angka dengan pemisah ribuan Indonesia.
 */
export function formatNumberId(value: number | null | undefined): string {
	if (value === null || value === undefined || Number.isNaN(value)) return '0';
	return new Intl.NumberFormat('id-ID').format(value);
}

/**
 * Kembalikan kelas warna Tailwind untuk kode status HTTP (2xx/3xx/4xx/5xx).
 */
export function httpStatusClass(code: number): string {
	if (code >= 200 && code < 300) {
		return 'bg-emerald-500/15 text-emerald-400 border-emerald-500/35';
	}
	if (code >= 300 && code < 400) {
		return 'bg-sky-500/15 text-sky-400 border-sky-500/35';
	}
	if (code >= 400 && code < 500) {
		return 'bg-amber-500/15 text-amber-300 border-amber-500/35';
	}
	return 'bg-rose-500/20 text-rose-300 border-rose-500/40';
}

export function httpStatusCategory(code: number): '2xx' | '3xx' | '4xx' | '5xx' {
	if (code >= 200 && code < 300) return '2xx';
	if (code >= 300 && code < 400) return '3xx';
	if (code >= 400 && code < 500) return '4xx';
	return '5xx';
}

/**
 * Format string JSON agar rapi; jika bukan JSON valid kembalikan apa adanya.
 */
export function formatJsonSafe(raw: string): string {
	const trimmed = raw.trim();
	if (!trimmed) return '';
	try {
		return JSON.stringify(JSON.parse(trimmed), null, 2);
	} catch {
		return raw;
	}
}
