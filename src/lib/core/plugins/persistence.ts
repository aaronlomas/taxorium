import type { FuentePlugins } from './sources';

/**
 * Persistencia del estado de instalacion y fuente de descubrimiento de plugins.
 * Guarda en localStorage los IDs de plugins instalados y el modo de busqueda (local o exterior).
 */

const STORAGE_KEY = 'taxor_installed_plugins_v1';
const SOURCE_STORAGE_KEY = 'taxor_plugin_source_v1';

export function cargarInstalados(): Set<string> {
	if (typeof window === 'undefined') return new Set();
	try {
		const raw = window.localStorage.getItem(STORAGE_KEY);
		if (raw) {
			const parsed = JSON.parse(raw);
			if (Array.isArray(parsed)) return new Set<string>(parsed);
		}
	} catch {
		// storage corrupto — ignorar
	}
	return new Set();
}

export function guardarInstalados(ids: string[]): void {
	if (typeof window === 'undefined') return;
	try {
		window.localStorage.setItem(STORAGE_KEY, JSON.stringify(ids));
	} catch {
		// storage lleno o bloqueado — ignorar
	}
}

export function cargarFuentePlugins(): FuentePlugins {
	if (typeof window === 'undefined') return 'local';
	try {
		const raw = window.localStorage.getItem(SOURCE_STORAGE_KEY);
		if (raw === 'local' || raw === 'remoto') return raw;
	} catch {
		// storage bloqueado — usar local por defecto
	}
	return 'local';
}

export function guardarFuentePlugins(fuente: FuentePlugins): void {
	if (typeof window === 'undefined') return;
	try {
		window.localStorage.setItem(SOURCE_STORAGE_KEY, fuente);
	} catch {
		// storage lleno o bloqueado — ignorar
	}
}
