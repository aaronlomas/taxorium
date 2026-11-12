import { writable, derived, get } from 'svelte/store';
import { invoke } from '@tauri-apps/api/core';
import { cashClient } from './api';
import { configLocalClient } from '$lib/integrations/tauri/deviceConfig';
import type {
	AbrirCajaPayload,
	ActualizarCajaTerminalPayload,
	CajaMovimiento,
	CajaSesion,
	CajaTerminal,
	CerrarCajaPayload,
	CrearCajaTerminalPayload,
	CrearMovimientoPayload
} from './types';

const CONFIG_MODULO_CAJA = 'modulo_caja_activo';

export interface CashState {
	sesionActiva: CajaSesion | null;
	movimientos: CajaMovimiento[];
	historial: CajaSesion[];
	moduloActivo: boolean;
	loading: boolean;
	error: string | null;
}

function createCashStore() {
	const { subscribe, set, update } = writable<CashState>({
		sesionActiva: null,
		movimientos: [],
		historial: [],
		moduloActivo: false,
		loading: false,
		error: null
	});

	return {
		subscribe,

		/** Carga el estado del módulo, la sesión activa y los movimientos */
		async load() {
			update((s) => ({ ...s, loading: true, error: null }));
			try {
				// Leer preferencia del usuario en config_local (opcional)
				let moduloActivo = false;
				try {
					const cfg = await configLocalClient.getAll();
					moduloActivo = cfg[CONFIG_MODULO_CAJA] === '1';
				} catch {
					// Fallback si no hay config
				}

				const sesion = await cashClient.getSesionActiva();
				let movimientos: CajaMovimiento[] = [];
				if (sesion) {
					try {
						movimientos = await cashClient.getMovimientos(sesion.id);
					} catch (eMov) {
						console.error('Error cargando movimientos de la caja activa:', eMov);
					}
				}

				update((s) => ({
					...s,
					moduloActivo,
					sesionActiva: sesion,
					movimientos,
					loading: false
				}));
			} catch (e) {
				const error = e instanceof Error ? e.message : String(e);
				update((s) => ({ ...s, loading: false, error }));
			}
		},

		/** Activa o desactiva la obligatoriedad / uso del módulo de caja */
		async setModuloActivo(activo: boolean) {
			try {
				await configLocalClient.set(CONFIG_MODULO_CAJA, activo ? '1' : '0');
				update((s) => ({ ...s, moduloActivo: activo }));
			} catch (e) {
				console.error('No se pudo guardar la configuración de caja:', e);
			}
		},

		/** Abre una nueva sesión de caja con fondo inicial */
		async abrirCaja(payload: AbrirCajaPayload) {
			update((s) => ({ ...s, loading: true, error: null }));
			try {
				const sesion = await cashClient.abrirCaja(payload);
				const movimientos = await cashClient.getMovimientos(sesion.id);
				update((s) => ({
					...s,
					sesionActiva: sesion,
					movimientos,
					loading: false
				}));
				return sesion;
			} catch (e) {
				const error = e instanceof Error ? e.message : String(e);
				update((s) => ({ ...s, loading: false, error }));
				throw e;
			}
		},

		/** Cierra la sesión activa realizando el arqueo de efectivo */
		async cerrarCaja(payload: CerrarCajaPayload) {
			update((s) => ({ ...s, loading: true, error: null }));
			try {
				const sesion = await cashClient.cerrarCaja(payload);
				update((s) => ({
					...s,
					sesionActiva: null,
					movimientos: [],
					historial: [sesion, ...s.historial.filter((h) => h.id !== sesion.id)],
					loading: false
				}));
				return sesion;
			} catch (e) {
				const error = e instanceof Error ? e.message : String(e);
				update((s) => ({ ...s, loading: false, error }));
				throw e;
			}
		},

		/** Registra un movimiento manual (entrada o salida de efectivo) */
		async registrarMovimiento(payload: CrearMovimientoPayload) {
			try {
				const mov = await cashClient.registrarMovimiento(payload);
				// Recargar sesión activa para refrescar los totales calculados
				const sesion = await cashClient.getSesionActiva();
				update((s) => ({
					...s,
					sesionActiva: sesion,
					movimientos: [mov, ...s.movimientos]
				}));
				return mov;
			} catch (e) {
				const error = e instanceof Error ? e.message : String(e);
				update((s) => ({ ...s, error }));
				throw e;
			}
		},

		/** Carga el historial de sesiones cerradas */
		async cargarHistorial(limit = 30) {
			try {
				const historial = await cashClient.getHistorial(limit);
				update((s) => ({ ...s, historial }));
				return historial;
			} catch (e) {
				console.error('Error cargando historial de cajas:', e);
			}
		},

		/** Recarga solo los movimientos y sesión activa (útil tras una venta) */
		async refresh() {
			try {
				const sesion = await cashClient.getSesionActiva();
				let movimientos: CajaMovimiento[] = [];
				if (sesion) {
					try {
						movimientos = await cashClient.getMovimientos(sesion.id);
					} catch (eMov) {
						console.error('Error cargando movimientos de la caja activa:', eMov);
					}
				}
				update((s) => ({ ...s, sesionActiva: sesion, movimientos }));
			} catch {
				// Silencioso
			}
		}
	};
}

export const cashStore = createCashStore();

function createCajasStore() {
	const { subscribe, set, update } = writable<CajaTerminal[]>([]);

	return {
		subscribe,
		load: async () => {
			try {
				const data = await cashClient.getCajas();

				// Asegurar que la caja "Admin" tenga la IP real del nodo
				let localIp: string | null = null;
				try {
					if (
						typeof window !== 'undefined' &&
						(window.__TAURI_INTERNALS__ || (window as any).__TAURI__)
					) {
						localIp = await invoke<string>('get_local_ip');
					}
				} catch {
					// fuera de Tauri o sin red local
				}

				const enriched = data.map((c) =>
					(c.nombre.toLowerCase() === 'admin' || c.nombre.toLowerCase() === 'administrador') &&
					localIp &&
					!c.ip
						? { ...c, ip: localIp }
						: c
				);

				set(enriched);
				return enriched;
			} catch (e) {
				console.error('Error cargando terminales de caja:', e);
				return [];
			}
		},
		create: async (nombre: string, ip: string | null = null) => {
			const nueva = await cashClient.createCaja({ nombre, ip });
			update((list) => {
				const existe = list.some((c) => c.nombre.toUpperCase() === nueva.nombre.toUpperCase());
				if (!existe) {
					return [...list, nueva];
				}
				return list;
			});
			return nueva;
		},
		edit: async (id: number, payload: ActualizarCajaTerminalPayload) => {
			const actualizada = await cashClient.updateCaja(id, payload);
			update((list) => list.map((c) => (c.id === id ? actualizada : c)));
			return actualizada;
		},
		remove: async (id: number) => {
			await cashClient.deleteCaja(id);
			update((list) => list.filter((c) => c.id !== id));
		}
	};
}

export const cajasStore = createCajasStore();

export const cajasOptions = derived(cajasStore, ($cajas) =>
	$cajas.map((c) => ({
		value: c.nombre,
		label: c.nombre
	}))
);

function createSesionesCajaStore() {
	const { subscribe, set, update } = writable<CajaSesion[]>([]);

	return {
		subscribe,
		load: async (fechaInicio?: string, fechaFin?: string) => {
			const data = await cashClient.getSesiones(fechaInicio, fechaFin);
			set(data);
			return data;
		},
		remove: async (id: number) => {
			await cashClient.deleteSesion(id);
			update((list) => list.filter((s) => s.id !== id));
		}
	};
}

export const sesionesCajaStore = createSesionesCajaStore();
