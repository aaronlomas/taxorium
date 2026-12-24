import { derived, writable } from 'svelte/store';
import { isTauri } from '@tauri-apps/api/core';
import { platform } from '@tauri-apps/plugin-os';

export type PlataformaTipo = 'desktop' | 'android' | 'ios' | 'web';

export interface PlataformaState {
	tipo: PlataformaTipo;
	/** `true` en Android/iOS o en la vista previa web de desarrollo. */
	esMovil: boolean;
	esAndroid: boolean;
	/** `true` cuando corre dentro del WebView de Tauri (incluye móvil). */
	esTauri: boolean;
}

const PREVIEW_KEY = 'taxorium_mobile_preview';

function detectarPlataforma(): PlataformaState {
	if (typeof window === 'undefined') {
		return { tipo: 'desktop', esMovil: false, esAndroid: false, esTauri: false };
	}

	// En `pnpm dev` se puede previsualizar el modo móvil en el navegador con
	// `?movil=1` (y volver al escritorio con `?movil=0`).
	if (import.meta.env.DEV) {
		try {
			const param = new URLSearchParams(window.location.search).get('movil');
			if (param === '1') localStorage.setItem(PREVIEW_KEY, '1');
			else if (param === '0') localStorage.removeItem(PREVIEW_KEY);
			if (localStorage.getItem(PREVIEW_KEY) === '1') {
				return { tipo: 'android', esMovil: true, esAndroid: true, esTauri: isTauri() };
			}
		} catch {
			// Sin localStorage se continúa con la detección real.
		}
	}

	if (isTauri()) {
		try {
			const actual = platform();
			const esAndroid = actual === 'android';
			const esIos = actual === 'ios';
			if (esAndroid || esIos) {
				return { tipo: esAndroid ? 'android' : 'ios', esMovil: true, esAndroid, esTauri: true };
			}
			return { tipo: 'desktop', esMovil: false, esAndroid: false, esTauri: true };
		} catch {
			// Si el plugin OS no respondiera, se usa la detección por user agent.
		}
	}

	const ua = navigator.userAgent;
	const esAndroid = /Android/i.test(ua);
	const esIos = /iPhone|iPad|iPod/i.test(ua);
	return {
		tipo: esAndroid ? 'android' : esIos ? 'ios' : 'web',
		esMovil: esAndroid || esIos,
		esAndroid,
		esTauri: false
	};
}

export const plataformaStore = writable<PlataformaState>(detectarPlataforma());

export const esMovil = derived(plataformaStore, ($plataforma) => $plataforma.esMovil);
export const esAndroid = derived(plataformaStore, ($plataforma) => $plataforma.esAndroid);
