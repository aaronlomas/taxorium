import { writable } from 'svelte/store';
import { listen } from '@tauri-apps/api/event';

export type LogLevel = 'error' | 'warn' | 'info';
export type LogLayer = 'rust_core' | 'svelte_ui' | 'tauri_ipc';

export interface LogErrorInfo {
	type?: string;
	code?: string;
	message: string;
}

export interface LogEntry {
	id: number;
	level: LogLevel;
	layer: LogLayer;
	message: string;
	source: string;
	timestamp: Date;
	app_version: string;
	os_info: string;
	device_id: string;
	trace_id: string;
	event: string;
	context?: Record<string, unknown>;
	error?: LogErrorInfo;
}

export interface LogOptions {
	layer?: LogLayer;
	event?: string;
	context?: Record<string, unknown>;
	error?: unknown;
	trace_id?: string;
	/** Permite conservar el timestamp original de un evento del backend. */
	timestamp?: Date;
	/** Los eventos que ya vienen persistidos desde Rust no se reescriben. */
	persist?: boolean;
}

interface PersistedLog {
	timestamp: string;
	level: string;
	layer: LogLayer;
	app_version: string;
	os_info: string;
	device_id: string;
	trace_id: string;
	event: string;
	message: string;
	context?: Record<string, unknown>;
	error?: LogErrorInfo;
}

interface BackendLogPayload extends Partial<PersistedLog> {
	source?: string;
}

interface LogMetadata {
	app_version: string;
	os_info: string;
	device_id: string;
}

let _idCounter = 0;
let metadataReady = false;

const metadata: LogMetadata = {
	app_version: '0.0.0',
	os_info: detectOsInfo(),
	device_id: 'desconocido'
};

function isTauri(): boolean {
	return (
		typeof window !== 'undefined' &&
		Boolean(
			(window as unknown as { __TAURI_INTERNALS__?: unknown }).__TAURI_INTERNALS__ ||
			(window as unknown as { __TAURI__?: unknown }).__TAURI__
		)
	);
}

function detectOsInfo(): string {
	if (typeof navigator === 'undefined') return 'desconocido';

	const ua = navigator.userAgent;
	const platform = navigator.platform || 'desconocido';

	if (/Windows NT 10\.0/.test(ua)) return `Windows 10/11 (${platform})`;
	if (/Windows NT 6\.3/.test(ua)) return `Windows 8.1 (${platform})`;
	if (/Windows NT 6\.1/.test(ua)) return `Windows 7 (${platform})`;
	if (/Android/.test(ua)) return `Android (${platform})`;
	if (/Mac OS X/.test(ua)) return `macOS (${platform})`;
	if (/Linux/.test(ua)) return `Linux (${platform})`;

	return platform;
}

function newTraceId(): string {
	if (typeof crypto !== 'undefined' && typeof crypto.randomUUID === 'function') {
		return crypto.randomUUID();
	}

	return `t-${Date.now().toString(16)}-${Math.random().toString(16).slice(2, 10)}`;
}

function normalizeError(error: unknown): LogErrorInfo | undefined {
	if (error === undefined || error === null) return undefined;
	if (typeof error === 'string') return { message: error };

	if (error instanceof Error) {
		const candidate = error as Error & { code?: string | number };
		return {
			type: candidate.name || 'Error',
			code: candidate.code !== undefined ? String(candidate.code) : undefined,
			message: candidate.message
		};
	}

	if (typeof error === 'object') {
		const candidate = error as { type?: string; code?: string | number; message?: string };
		return {
			type: candidate.type,
			code: candidate.code !== undefined ? String(candidate.code) : undefined,
			message: candidate.message ?? JSON.stringify(error)
		};
	}

	return { message: String(error) };
}

function redactSecrets(message: string): string {
	return message
		.replace(
			/(password|passwd|clave[_a-z]*|token|secret|pin)(\s*[:=]\s*)([^\s,;"'}]+)/gi,
			'$1$2***'
		)
		.replace(/eyJ[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}\.[A-Za-z0-9_-]{8,}/g, '<jwt>');
}

async function loadMetadata() {
	if (metadataReady || !isTauri()) return;
	metadataReady = true;

	try {
		const { getVersion } = await import('@tauri-apps/api/app');
		metadata.app_version = await getVersion();
	} catch {
		// Sin versión disponible: se conserva el valor por defecto.
	}

	try {
		const { invoke } = await import('@tauri-apps/api/core');
		const deviceId = await invoke<string>('get_device_id');
		if (deviceId) metadata.device_id = deviceId;
	} catch {
		// El identificador del equipo es opcional para el log.
	}
}

async function persistEntry(entry: LogEntry) {
	if (!isTauri()) return;

	const payload: PersistedLog = {
		timestamp: entry.timestamp.toISOString(),
		level: entry.level.toUpperCase(),
		layer: entry.layer,
		app_version: entry.app_version,
		os_info: entry.os_info,
		device_id: entry.device_id,
		trace_id: entry.trace_id,
		event: entry.event,
		message: entry.message,
		context: entry.context,
		error: entry.error
	};

	try {
		const plugin = await import('@tauri-apps/plugin-log');
		const line = JSON.stringify(payload);
		if (entry.level === 'error') await plugin.error(line);
		else if (entry.level === 'warn') await plugin.warn(line);
		else await plugin.info(line);
	} catch {
		// Si el plugin no está disponible, el log sigue visible en memoria.
	}
}

function createTaxoLogStore() {
	const { subscribe, update } = writable<LogEntry[]>([]);

	function push(
		level: LogLevel,
		message: string,
		source = 'app',
		options: LogOptions = {}
	): LogEntry {
		const entry: LogEntry = {
			id: _idCounter++,
			level,
			layer: options.layer ?? 'svelte_ui',
			message: redactSecrets(message),
			source,
			timestamp: options.timestamp ?? new Date(),
			app_version: metadata.app_version,
			os_info: metadata.os_info,
			device_id: metadata.device_id,
			trace_id: options.trace_id ?? newTraceId(),
			event: options.event ?? source,
			context: options.context,
			error: normalizeError(options.error)
		};

		update((entries) => [...entries, entry]);

		if (options.persist !== false) {
			void persistEntry(entry);
		}

		return entry;
	}

	async function initListener() {
		if (!isTauri()) return;
		await loadMetadata();

		await listen<BackendLogPayload>('taxo://log', (event) => {
			const payload = event.payload ?? {};
			const level = (payload.level?.toLowerCase() as LogLevel) ?? 'info';
			const source = payload.event ?? payload.source ?? 'backend';
			const timestamp = payload.timestamp ? new Date(payload.timestamp) : new Date();

			push(level, payload.message ?? '', source, {
				layer: (payload.layer as LogLayer) ?? 'rust_core',
				event: payload.event ?? source,
				context: payload.context,
				error: payload.error,
				trace_id: payload.trace_id,
				timestamp: Number.isNaN(timestamp.getTime()) ? undefined : timestamp,
				persist: false
			});
		});
	}

	return {
		subscribe,
		log: push,
		info: (msg: string, src?: string, options?: LogOptions) => push('info', msg, src, options),
		warn: (msg: string, src?: string, options?: LogOptions) => push('warn', msg, src, options),
		error: (msg: string, src?: string, options?: LogOptions) => push('error', msg, src, options),
		initListener
	};
}

export const taxoLog = createTaxoLogStore();
