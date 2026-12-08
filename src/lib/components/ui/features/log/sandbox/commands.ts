import type { LogEntry } from '$lib/features/taxoLog';

export type SandboxResult =
	| { ok: true; entries: LogEntry[]; label: string }
	| { ok: false; error: string; entries: LogEntry[] };

function parseDateToken(token: string): Date | null {
	const trimmed = token.trim();
	if (!trimmed) return null;

	// YYYY-MM-DD o YYYY-MM-DDTHH:mm o YYYY-MM-DD HH:mm
	const isoMatch = trimmed.match(/^(\d{4})-(\d{2})-(\d{2})(?:[T\s](\d{2}):(\d{2})(?::(\d{2}))?)?$/);
	if (isoMatch) {
		const [, y, m, d, hh = '00', mm = '00', ss = '00'] = isoMatch;
		const date = new Date(Number(y), Number(m) - 1, Number(d), Number(hh), Number(mm), Number(ss));
		return Number.isNaN(date.getTime()) ? null : date;
	}

	// DD/MM/YYYY o DD/MM/YYYY HH:mm
	const latamMatch = trimmed.match(
		/^(\d{2})\/(\d{2})\/(\d{4})(?:\s+(\d{2}):(\d{2})(?::(\d{2}))?)?$/
	);
	if (latamMatch) {
		const [, d, m, y, hh = '00', mm = '00', ss = '00'] = latamMatch;
		const date = new Date(Number(y), Number(m) - 1, Number(d), Number(hh), Number(mm), Number(ss));
		return Number.isNaN(date.getTime()) ? null : date;
	}

	return null;
}

function isDateOnlyToken(token: string): boolean {
	return /^\d{4}-\d{2}-\d{2}$/.test(token.trim()) || /^\d{2}\/\d{2}\/\d{4}$/.test(token.trim());
}

function endOfDay(date: Date): Date {
	const d = new Date(date);
	d.setHours(23, 59, 59, 999);
	return d;
}

function startOfDay(date: Date): Date {
	const d = new Date(date);
	d.setHours(0, 0, 0, 0);
	return d;
}

function help(): string {
	return [
		'Comandos disponibles:',
		'log -h <n>                  Últimos N eventos',
		'log -h <n> reverse          Primeros N eventos',
		'log -h -f <desde> <hasta>   Eventos por rango de fecha (YYYY-MM-DD o DD/MM/YYYY)'
	].join('\n');
}

export function runSandboxCommand(input: string, entries: LogEntry[]): SandboxResult {
	const raw = input.trim();
	if (!raw) {
		return { ok: false, error: 'Ingresa un comando.', entries: [] };
	}

	// Soporta fecha con hora como token entre comillas simples o dobles.
	const tokens: string[] = [];
	const re = /"([^"]+)"|'([^']+)'|(\S+)/g;
	let match: RegExpExecArray | null;
	while ((match = re.exec(raw)) !== null) {
		tokens.push(match[1] ?? match[2] ?? match[3]);
	}

	const [cmd, flag, ...rest] = tokens;

	if (cmd?.toLowerCase() === 'help') {
		return { ok: false, error: help(), entries: [] };
	}

	if (cmd?.toLowerCase() !== 'log' || flag?.toLowerCase() !== '-h') {
		return {
			ok: false,
			error: `Comando no reconocido.\n${help()}`,
			entries: []
		};
	}

	if (rest.length === 0) {
		return { ok: false, error: `Faltan parámetros.\n${help()}`, entries: [] };
	}

	// log -h -f <fecha> <fecha>
	if (rest[0].toLowerCase() === '-f') {
		const fromToken = rest[1];
		const toToken = rest[2];
		if (!fromToken || !toToken) {
			return {
				ok: false,
				error: 'Debes indicar dos fechas: log -h -f <desde> <hasta>',
				entries: []
			};
		}

		const fromParsed = parseDateToken(fromToken);
		const toParsed = parseDateToken(toToken);
		if (!fromParsed || !toParsed) {
			return {
				ok: false,
				error: 'Formato de fecha no válido. Usa YYYY-MM-DD o DD/MM/YYYY.',
				entries: []
			};
		}

		const from = isDateOnlyToken(fromToken) ? startOfDay(fromParsed) : fromParsed;
		const to = isDateOnlyToken(toToken) ? endOfDay(toParsed) : toParsed;

		if (from.getTime() > to.getTime()) {
			return { ok: false, error: 'La fecha inicial no puede ser mayor que la final.', entries: [] };
		}

		const filtered = entries.filter((e) => {
			const t = e.timestamp.getTime();
			return t >= from.getTime() && t <= to.getTime();
		});

		return {
			ok: true,
			entries: filtered,
			label: `Eventos entre ${from.toLocaleString('es-PE')} y ${to.toLocaleString('es-PE')} (${filtered.length})`
		};
	}

	// log -h <n> [reverse]
	const n = Number(rest[0]);
	if (!Number.isInteger(n) || n <= 0) {
		return {
			ok: false,
			error: 'N debe ser un número entero mayor a 0.',
			entries: []
		};
	}

	const mode = (rest[1] ?? '').toLowerCase();
	if (mode && mode !== 'reverse') {
		return {
			ok: false,
			error: `Parámetro no reconocido: "${rest[1]}". Usa "reverse" o déjalo vacío.`,
			entries: []
		};
	}

	if (mode === 'reverse') {
		const selected = entries.slice(0, n);
		return {
			ok: true,
			entries: selected,
			label: `Primeros ${selected.length} eventos`
		};
	}

	const selected = entries.slice(-n);
	return {
		ok: true,
		entries: selected,
		label: `Últimos ${selected.length} eventos`
	};
}
