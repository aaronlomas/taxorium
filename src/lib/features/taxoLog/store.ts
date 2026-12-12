import { get, writable } from 'svelte/store';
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
	source?: string;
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

	try {
		const { invoke } = await import('@tauri-apps/api/core');
		const record: PersistedLog = {
			timestamp: entry.timestamp.toISOString(),
			level: entry.level,
			layer: entry.layer,
			app_version: entry.app_version,
			os_info: entry.os_info,
			device_id: entry.device_id,
			trace_id: entry.trace_id,
			event: entry.event,
			source: entry.source,
			message: entry.message,
			context: entry.context,
			error: entry.error
		};
		await invoke('write_ui_log', { record });
	} catch {
		// No propagar errores de persistencia de log para evitar bucles infinitos.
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

function normalizeLevel(raw?: string): LogLevel {
	const value = raw?.toLowerCase();
	if (value === 'error' || value === 'warn' || value === 'info') return value;
	return 'info';
}

function normalizeLayer(raw?: string): LogLayer {
	if (raw === 'rust_core' || raw === 'svelte_ui' || raw === 'tauri_ipc') return raw;
	return 'rust_core';
}

/**
 * Carga el historial completo de logs persistidos en disco y lo combina con los
 * eventos en vivo de la sesión actual (sin modificar el store en vivo `$taxoLog`).
 */
export async function loadAuditLogs(): Promise<LogEntry[]> {
	const live = get(taxoLog);
	if (!isTauri()) return live;

	try {
		const { invoke } = await import('@tauri-apps/api/core');
		const persisted = await invoke<BackendLogPayload[]>('read_audit_logs');

		const seenTraceIds = new Set<string>();
		const merged: LogEntry[] = [];
		let syntheticId = -1;

		for (const item of persisted) {
			const traceId = item.trace_id ?? `disk-${syntheticId}`;
			if (seenTraceIds.has(traceId)) continue;
			seenTraceIds.add(traceId);

			const parsedDate = item.timestamp ? new Date(item.timestamp) : new Date(0);
			const timestamp = Number.isNaN(parsedDate.getTime()) ? new Date(0) : parsedDate;

			merged.push({
				id: syntheticId--,
				level: normalizeLevel(item.level),
				layer: normalizeLayer(item.layer),
				message: item.message ?? '',
				source: item.source ?? item.event ?? 'backend',
				timestamp,
				app_version: item.app_version ?? '0.0.0',
				os_info: item.os_info ?? 'desconocido',
				device_id: item.device_id ?? 'desconocido',
				trace_id: traceId,
				event: item.event ?? item.source ?? 'backend',
				context: item.context,
				error: item.error
			});
		}

		for (const entry of live) {
			if (entry.trace_id && seenTraceIds.has(entry.trace_id)) continue;
			if (entry.trace_id) seenTraceIds.add(entry.trace_id);
			merged.push(entry);
		}

		merged.sort((a, b) => a.timestamp.getTime() - b.timestamp.getTime());
		return merged;
	} catch {
		return live;
	}
}
