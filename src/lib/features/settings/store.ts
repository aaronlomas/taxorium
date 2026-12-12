import { writable } from 'svelte/store';
import { configLocalClient } from '$lib/integrations/tauri/deviceConfig';

/**
 * Tarifa del ICBPER por bolsa plástica. La ley la mantiene en S/ 0.50 por unidad
 * desde 2019, pero se expone como configuración editable (Ajustes) para no
 * recompilar si cambia.
 */
export const ICBPER_TASA_DEFAULT = 0.5;

const CLAVE = 'icbper_tasa';

function createIcbperStore() {
	const { subscribe, set } = writable<number>(ICBPER_TASA_DEFAULT);

	return {
		subscribe,

		/** Lee la tarifa guardada en SQLite local; si no existe o es inválida usa 0.50. */
		async load() {
			try {
				const cfg = await configLocalClient.getAll();
				const tasa = Number(cfg[CLAVE]);
				if (Number.isFinite(tasa) && tasa >= 0) set(tasa);
			} catch {
				// Sin Tauri (p. ej. build web) o sin config: se mantiene el default.
			}
		},

		/** Guarda la tarifa en SQLite local y actualiza el store. */
		async setTasa(tasa: number) {
			const valor = Number.isFinite(tasa) && tasa >= 0 ? tasa : ICBPER_TASA_DEFAULT;
			set(valor);
			try {
				await configLocalClient.set(CLAVE, String(valor));
			} catch (e) {
				console.warn('No se pudo guardar la tarifa ICBPER:', e);
			}
		}
	};
}

export const icbperStore = createIcbperStore();

/**
 * Posición de la barra lateral. Es una preferencia por equipo: se guarda en
 * localStorage para no depender de la sesión ni de la red.
 */
const CLAVE_BARRA_LATERAL = 'barra_lateral_derecha';

function leerBarraLateralDerecha(): boolean {
	try {
		return localStorage.getItem(CLAVE_BARRA_LATERAL) === 'true';
	} catch {
		return false;
	}
}

function createBarraLateralStore() {
	const { subscribe, set } = writable<boolean>(leerBarraLateralDerecha());

	return {
		subscribe,

		setDerecha(derecha: boolean) {
			set(derecha);
			try {
				localStorage.setItem(CLAVE_BARRA_LATERAL, String(derecha));
			} catch {
				// localStorage no disponible: la preferencia dura solo la sesión.
			}
		}
	};
}

export const barraLateralDerecha = createBarraLateralStore();

/** Visibilidad de la barra lateral. Por defecto visible. */
const CLAVE_BARRA_LATERAL_VISIBLE = 'barra_lateral_visible';

function leerBarraLateralVisible(): boolean {
	try {
		const guardado = localStorage.getItem(CLAVE_BARRA_LATERAL_VISIBLE);
		return guardado === null ? true : guardado === 'true';
	} catch {
		return true;
	}
}

function createBarraLateralVisibleStore() {
	const { subscribe, set, update } = writable<boolean>(leerBarraLateralVisible());

	return {
		subscribe,

		setVisible(visible: boolean) {
			set(visible);
			try {
				localStorage.setItem(CLAVE_BARRA_LATERAL_VISIBLE, String(visible));
			} catch {
				// localStorage no disponible: la preferencia dura solo la sesión.
			}
		},

		alternar() {
			update((visible) => {
				const nuevo = !visible;
				try {
					localStorage.setItem(CLAVE_BARRA_LATERAL_VISIBLE, String(nuevo));
				} catch {
					// localStorage no disponible: la preferencia dura solo la sesión.
				}
				return nuevo;
			});
		}
	};
}

export const barraLateralVisible = createBarraLateralVisibleStore();
