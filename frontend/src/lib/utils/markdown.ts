function escapeHtml(text: string): string {
	return text
		.replace(/&/g, '&amp;')
		.replace(/</g, '&lt;')
		.replace(/>/g, '&gt;')
		.replace(/"/g, '&quot;')
		.replace(/'/g, '&#39;');
}

function sanitizeUrl(url: string): string {
	const trimmed = url.trim();
	if (
		trimmed.startsWith('http://') ||
		trimmed.startsWith('https://') ||
		trimmed.startsWith('/') ||
		trimmed.startsWith('#') ||
		trimmed.startsWith('mailto:')
	) {
		return trimmed.replace(/"/g, '&quot;');
	}
	return '#';
}

function renderInline(escaped: string): string {
	const codeTokens: string[] = [];

	// Protect inline code spans first so markdown syntax inside backticks is untouched
	let out = escaped.replace(/`([^`]+)`/g, (_m, code: string) => {
		const idx = codeTokens.length;
		codeTokens.push(`<code>${code}</code>`);
		return `\u0000CODE_${idx}\u0000`;
	});

	// Links [label](url)
	out = out.replace(/\[([^\]]+)\]\(([^)]+)\)/g, (_m, label: string, url: string) => {
		const safeHref = sanitizeUrl(url);
		const isExternal = safeHref.startsWith('http://') || safeHref.startsWith('https://');
		const extra = isExternal ? ' target="_blank" rel="noopener noreferrer"' : '';
		return `<a href="${safeHref}"${extra}>${label}</a>`;
	});

	// Bold (**text** or __text__)
	out = out.replace(/\*\*([^*]+)\*\*/g, '<strong>$1</strong>');
	out = out.replace(/__([^_]+)__/g, '<strong>$1</strong>');

	// Italic (*text* or _text_)
	out = out.replace(/(^|[^*])\*([^*]+)\*(?!\*)/g, '$1<em>$2</em>');
	out = out.replace(/(^|\s)_([^_]+)_(?=\s|$|[.,!?;:])/g, '$1<em>$2</em>');

	// Restore inline code spans
	out = out.replace(/\u0000CODE_(\d+)\u0000/g, (_m, i: string) => codeTokens[Number(i)] ?? '');

	return out;
}

/**
 * Safe Markdown-to-HTML renderer: escapes all raw HTML first before parsing
 * headings (h1-h4), bullet/numbered lists, bold, italic, inline code, fenced
 * code blocks, links, and horizontal rules.
 */
export function renderMarkdown(markdown: string | null | undefined): string {
	if (!markdown || !markdown.trim()) return '';

	const lines = markdown.replace(/\r\n/g, '\n').split('\n');
	const html: string[] = [];

	let inCodeBlock = false;
	let codeLang = '';
	let codeLines: string[] = [];
	let listType: 'ul' | 'ol' | null = null;
	let paragraphLines: string[] = [];

	const flushParagraph = () => {
		if (paragraphLines.length > 0) {
			const joined = paragraphLines.map((l) => renderInline(escapeHtml(l))).join('<br />');
			html.push(`<p>${joined}</p>`);
			paragraphLines = [];
		}
	};

	const closeList = () => {
		if (listType) {
			html.push(`</${listType}>`);
			listType = null;
		}
	};

	for (const line of lines) {
		const fenceMatch = /^```(\S*)\s*$/.exec(line);
		if (fenceMatch) {
			flushParagraph();
			closeList();
			if (!inCodeBlock) {
				inCodeBlock = true;
				codeLang = fenceMatch[1] ?? '';
				codeLines = [];
			} else {
				const langAttr = codeLang
					? ` class="language-${escapeHtml(codeLang.replace(/[^a-zA-Z0-9_-]/g, ''))}"`
					: '';
				html.push(`<pre><code${langAttr}>${escapeHtml(codeLines.join('\n'))}</code></pre>`);
				inCodeBlock = false;
				codeLang = '';
				codeLines = [];
			}
			continue;
		}

		if (inCodeBlock) {
			codeLines.push(line);
			continue;
		}

		const trimmed = line.trim();
		if (!trimmed) {
			flushParagraph();
			closeList();
			continue;
		}

		// Horizontal rule
		if (/^([-*_])\1{2,}$/.test(trimmed)) {
			flushParagraph();
			closeList();
			html.push('<hr />');
			continue;
		}

		// Headings h1 - h4
		const headingMatch = /^(#{1,4})\s+(.+)$/.exec(trimmed);
		if (headingMatch) {
			flushParagraph();
			closeList();
			const level = headingMatch[1].length;
			html.push(`<h${level}>${renderInline(escapeHtml(headingMatch[2]))}</h${level}>`);
			continue;
		}

		// Unordered list
		const ulMatch = /^[-*+]\s+(.+)$/.exec(trimmed);
		if (ulMatch) {
			flushParagraph();
			if (listType !== 'ul') {
				closeList();
				listType = 'ul';
				html.push('<ul>');
			}
			html.push(`<li>${renderInline(escapeHtml(ulMatch[1]))}</li>`);
			continue;
		}

		// Ordered list
		const olMatch = /^\d+\.\s+(.+)$/.exec(trimmed);
		if (olMatch) {
			flushParagraph();
			if (listType !== 'ol') {
				closeList();
				listType = 'ol';
				html.push('<ol>');
			}
			html.push(`<li>${renderInline(escapeHtml(olMatch[1]))}</li>`);
			continue;
		}

		closeList();
		paragraphLines.push(trimmed);
	}

	if (inCodeBlock) {
		html.push(`<pre><code>${escapeHtml(codeLines.join('\n'))}</code></pre>`);
	}
	flushParagraph();
	closeList();

	return html.join('\n');
}
