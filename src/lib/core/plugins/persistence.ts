/**
 * Persistencia del estado de instalacion de plugins.
 * Guarda en localStorage los IDs de plugins instalados para sobrevivir reinicios.
 */

const STORAGE_KEY = 'taxor_installed_plugins_v1';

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

