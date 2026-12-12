import { writable } from 'svelte/store';
import { getCurrentWindow } from '@tauri-apps/api/window';

/**
 * Estado de la ventana principal. Se usa para quitar el redondeado cuando la
 * ventana está maximizada (ahí las esquinas deben ser rectas, como en el SO).
 */
const maximized = writable(false);

let unlisten: (() => void) | undefined;

export async function refreshWindowState() {
	try {
		maximized.set(await getCurrentWindow().isMaximized());
	} catch (e) {
		console.error(e);
	}
}

export async function initWindowState() {
	if (unlisten) return;

	await refreshWindowState();

	try {
		unlisten = await getCurrentWindow().listen('tauri://resize', refreshWindowState);
	} catch (e) {
		console.error(e);
	}
}

export function destroyWindowState() {
	unlisten?.();
	unlisten = undefined;
}

export const isMaximized = { subscribe: maximized.subscribe };
