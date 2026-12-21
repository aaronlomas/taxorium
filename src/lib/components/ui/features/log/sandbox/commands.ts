import type { LogEntry, LogLevel } from '$lib/features/taxoLog';

export type SandboxResult =
	| { ok: true; entries: LogEntry[]; label: string; message?: string }
	| { ok: false; error: string; entries: LogEntry[] };

export type SandboxCleanupParse =
	| { ok: true; target: 'log' | 'chat'; keep: 'all' | 'this-month'; yes: boolean }
	| { ok: false; error: string };

function tokenize(raw: string): string[] {
	const tokens: string[] = [];
	const re = /"([^"]+)"|'([^']+)'|(\S+)/g;
	let match: RegExpExecArray | null;
	while ((match = re.exec(raw)) !== null) {
		tokens.push(match[1] ?? match[2] ?? match[3]);
	}
	return tokens;
}

/**
 * Detecta los comandos destructivos:
 * - `log -d [--keep this-month] [-y]`
 * - `chat -d [--keep this-month] [-y]`
 *
 * Sin `--keep` se borra todo. Con `-y`/`--yes` se omite la confirmación.
 * Devuelve `null` si no es un comando `-d`.
 */
export function parseSandboxCleanup(input: string): SandboxCleanupParse | null {
	const raw = input.trim();
	if (!raw) return null;
	const tokens = tokenize(raw);
	const [cmd, flag, ...rest] = tokens;

	const comando = cmd?.toLowerCase();
	if ((comando !== 'log' && comando !== 'chat') || flag?.toLowerCase() !== '-d') {
		return null;
	}

	const uso = `Uso: ${comando} -d [--keep this-month] [-y]`;
	let keep: 'all' | 'this-month' = 'all';
	let yes = false;

	for (let i = 0; i < rest.length; i++) {
		const token = rest[i].toLowerCase();
		if (token === '-y' || token === '--yes') {
			yes = true;
			continue;
		}
		if (token === '--keep') {
			const value = rest[i + 1]?.toLowerCase();
			if (value !== 'this-month') {
				return {
					ok: false,
					error: `Valor no válido para --keep.\n${uso}`
				};
			}
			keep = 'this-month';
			i++;
			continue;
		}
		return {
			ok: false,
			error: `Parámetro no reconocido.\n${uso}`
		};
	}

	return { ok: true, target: comando, keep, yes };
}

const TYPE_ALIASES: Record<string, LogLevel> = {
	info: 'info',
	warn: 'warn',
	warning: 'warn',
	warnings: 'warn',
	error: 'error',
	err: 'error',
	errors: 'error'
};

const TYPE_DISPLAY: Record<LogLevel, string> = {
	info: 'info',
	warn: 'warn',
	error: 'error'
};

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
		'log -h <n> [type=<tipo>]                  Últimos N eventos',
		'log -h <n> reverse [type=<tipo>]          Primeros N eventos',
		'log -h -f <desde> <hasta> [type=<tipo>]   Eventos por rango de fecha (YYYY-MM-DD o DD/MM/YYYY)',
		'log -d [--keep this-month] [-y]           Borra todo o conserva el mes actual (omite confirmación con -y)',
		'chat -d [--keep this-month] [-y]          Borra todo el chat o conserva el mes actual (omite confirmación con -y)',
		'',
		'Tipos permitidos: type=info | type=warn | type=error'
	].join('\n');
}

function extractTypeFilter(tokens: string[]): {
	typeFilter: LogLevel | null;
	remaining: string[];
	error?: string;
} {
	let typeFilter: LogLevel | null = null;
	const remaining: string[] = [];

	for (const token of tokens) {
		if (/^type=/i.test(token)) {
			const rawType = token.slice(5).trim().toLowerCase();
			const mapped = TYPE_ALIASES[rawType];
			if (!mapped) {
				return {
					typeFilter: null,
					remaining: [],
					error: `Tipo de evento no válido: "${rawType}". Usa type=info, type=warn o type=error.`
				};
			}
			typeFilter = mapped;
		} else {
			remaining.push(token);
		}
	}

	return { typeFilter, remaining };
}

export function runSandboxCommand(input: string, entries: LogEntry[]): SandboxResult {
	const raw = input.trim();
	if (!raw) {
		return { ok: false, error: 'Ingresa un comando.', entries: [] };
	}

	// Soporta fecha con hora como token entre comillas simples o dobles.
	const tokens = tokenize(raw);

	const [cmd, flag, ...rawRest] = tokens;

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

	const { typeFilter, remaining: rest, error: typeError } = extractTypeFilter(rawRest);
	if (typeError) {
		return { ok: false, error: typeError, entries: [] };
	}

	if (rest.length === 0) {
		return { ok: false, error: `Faltan parámetros.\n${help()}`, entries: [] };
	}

	const scopedEntries = typeFilter
		? entries.filter((entry) => entry.level === typeFilter)
		: entries;
	const typeSuffix = typeFilter ? ` [${TYPE_DISPLAY[typeFilter]}]` : '';

	// log -h -f <fecha> <fecha> [type=<tipo>]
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

		const filtered = scopedEntries.filter((e) => {
			const t = e.timestamp.getTime();
			return t >= from.getTime() && t <= to.getTime();
		});

		return {
			ok: true,
			entries: filtered,
			label: `Eventos${typeSuffix} entre ${from.toLocaleString('es-PE')} y ${to.toLocaleString('es-PE')} (${filtered.length})`
		};
	}

	// log -h <n> [reverse] [type=<tipo>]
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
		const selected = scopedEntries.slice(0, n);
		return {
			ok: true,
			entries: selected,
			label: `Primeros ${selected.length} eventos${typeSuffix}`
		};
	}

	const selected = scopedEntries.slice(-n);
	return {
		ok: true,
		entries: selected,
		label: `Últimos ${selected.length} eventos${typeSuffix}`
	};
}
