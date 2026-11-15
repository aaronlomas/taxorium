import { writable } from 'svelte/store';
import { taxoLog } from '$lib/features/taxoLog';
import { restaurantClient } from './api';
import type {
	Ambiente,
	Comanda,
	CreateAmbientePayload,
	CreateMesaPayload,
	DetalleEstado,
	Mesa,
	MesaEstado,
	UpdateMesaPayload
} from './types';

interface RestaurantState {
	ambientes: Ambiente[];
	mesaSeleccionada: Mesa | null;
	comandaActiva: Comanda | null;
	loading: boolean;
	loadingComanda: boolean;
}

const LOG_SOURCE = 'restaurante';

function toErrorMessage(error: unknown, fallback: string): string {
	if (error instanceof Error) return error.message;
	if (typeof error === 'string') return error;
	if (
		error &&
		typeof error === 'object' &&
		'message' in error &&
		typeof error.message === 'string'
	) {
		return error.message;
	}
	return fallback;
}

/** Registra en el log cualquier fallo proveniente de la base de datos / backend. */
function logDbError(error: unknown, fallback: string): string {
	const message = toErrorMessage(error, fallback);
	taxoLog.error(message, LOG_SOURCE);
	return message;
}

function createRestaurantStore() {
	const { subscribe, update, set } = writable<RestaurantState>({
		ambientes: [],
		mesaSeleccionada: null,
		comandaActiva: null,
		loading: false,
		loadingComanda: false
	});

	async function cargarAmbientes() {
		update((s) => ({ ...s, loading: true }));
		try {
			const ambientes = await restaurantClient.getAmbientes();
			update((s) => ({
				...s,
				ambientes,
				loading: false,
				// Mantener mesaSeleccionada actualizada con los datos frescos del ambiente
				mesaSeleccionada: s.mesaSeleccionada
					? (ambientes.flatMap((a) => a.mesas).find((m) => m.id === s.mesaSeleccionada?.id) ?? null)
					: null
			}));
		} catch (e) {
			update((s) => ({ ...s, loading: false }));
			logDbError(e, 'Error al cargar ambientes');
		}
	}

	async function seleccionarMesa(mesa: Mesa | null) {
		if (!mesa) {
			update((s) => ({ ...s, mesaSeleccionada: null, comandaActiva: null }));
			return;
		}

		update((s) => ({ ...s, mesaSeleccionada: mesa, loadingComanda: true }));
		try {
			const comanda = await restaurantClient.getComandaActiva(mesa.id);
			update((s) => ({ ...s, comandaActiva: comanda, loadingComanda: false }));
		} catch (e) {
			update((s) => ({ ...s, loadingComanda: false }));
			logDbError(e, 'Error al obtener comanda');
		}
	}

	async function crearComanda(payload: {
		numeroComanda?: string;
		numeroPersonas?: number;
		mozo?: string | null;
	}) {
		let currentMesa: Mesa | null = null;
		update((s) => {
			currentMesa = s.mesaSeleccionada;
			return { ...s, loadingComanda: true };
		});

		if (!currentMesa) {
			update((s) => ({ ...s, loadingComanda: false }));
			throw new Error('No hay mesa seleccionada');
		}

		const mesaId = (currentMesa as Mesa).id;
		const numeroComanda =
			payload.numeroComanda || `CMD-${mesaId}-${Date.now().toString().slice(-4)}`;

		try {
			const comanda = await restaurantClient.createComanda({
				mesa_id: mesaId,
				numero_comanda: numeroComanda,
				numero_personas: payload.numeroPersonas ?? 1,
				mozo: payload.mozo ?? null
			});

			taxoLog.info(
				`Comanda ${comanda.numero_comanda} creada para la mesa ${mesaId}`,
				LOG_SOURCE
			);

			// Actualizar estado local y recargar mesas
			update((s) => ({ ...s, comandaActiva: comanda, loadingComanda: false }));
			await cargarAmbientes();
			return comanda;
		} catch (e) {
			update((s) => ({ ...s, loadingComanda: false }));
			logDbError(e, 'Error al crear comanda');
			throw e;
		}
	}

	async function agregarDetalle(payload: {
		productoId: number;
		cantidad: number;
		precioUnitario: number;
		notas?: string | null;
	}) {
		let currentComanda: Comanda | null = null;
		update((s) => {
			currentComanda = s.comandaActiva;
			return s;
		});

		if (!currentComanda) {
			throw new Error('No hay comanda activa');
		}

		try {
			const nuevoDetalle = await restaurantClient.addDetalle((currentComanda as Comanda).id, {
				producto_id: payload.productoId,
				cantidad: payload.cantidad,
				precio_unitario: payload.precioUnitario,
				notas: payload.notas ?? null
			});

			taxoLog.info(
				`Producto "${nuevoDetalle.producto_nombre}" agregado a la comanda ${(currentComanda as Comanda).numero_comanda}`,
				LOG_SOURCE
			);

			update((s) => {
				if (!s.comandaActiva) return s;
				return {
					...s,
					comandaActiva: {
						...s.comandaActiva,
						detalles: [...s.comandaActiva.detalles, nuevoDetalle]
					}
				};
			});
			return nuevoDetalle;
		} catch (e) {
			logDbError(e, 'Error al agregar producto');
			throw e;
		}
	}

	async function cambiarEstadoDetalle(detalleId: number, estado: DetalleEstado) {
		try {
			const actualizado = await restaurantClient.updateDetalleEstado(detalleId, { estado });
			taxoLog.info(
				`Producto "${actualizado.producto_nombre}" actualizado a estado ${estado}`,
				LOG_SOURCE
			);

			update((s) => {
				if (!s.comandaActiva) return s;
				return {
					...s,
					comandaActiva: {
						...s.comandaActiva,
						detalles: s.comandaActiva.detalles.map((d) => (d.id === detalleId ? actualizado : d))
					}
				};
			});
		} catch (e) {
			logDbError(e, 'Error al actualizar estado del producto');
			throw e;
		}
	}

	async function cambiarEstadoMesa(mesaId: number, estado: MesaEstado) {
		try {
			await restaurantClient.updateMesaEstado(mesaId, { estado });
			taxoLog.info(`Mesa ${mesaId} actualizada a estado ${estado}`, LOG_SOURCE);
			await cargarAmbientes();
		} catch (e) {
			logDbError(e, 'Error al actualizar estado de la mesa');
			throw e;
		}
	}

	async function finalizarComanda(comprobanteId?: number | null, limpiarMesa: boolean = false) {
		let currentComanda: Comanda | null = null;
		update((s) => {
			currentComanda = s.comandaActiva;
			return { ...s, loadingComanda: true };
		});

		if (!currentComanda) {
			update((s) => ({ ...s, loadingComanda: false }));
			throw new Error('No hay comanda activa para finalizar');
		}

		try {
			await restaurantClient.finalizarComanda((currentComanda as Comanda).id, {
				comprobante_id: comprobanteId ?? null,
				limpiar_mesa: limpiarMesa
			});

			taxoLog.info(
				`Comanda ${(currentComanda as Comanda).numero_comanda} finalizada${
					comprobanteId ? ` con comprobante ${comprobanteId}` : ''
				}`,
				LOG_SOURCE
			);

			update((s) => ({
				...s,
				comandaActiva: null,
				mesaSeleccionada: null,
				loadingComanda: false
			}));
			await cargarAmbientes();
		} catch (e) {
			update((s) => ({ ...s, loadingComanda: false }));
			logDbError(e, 'Error al finalizar comanda');
			throw e;
		}
	}

	async function crearAmbiente(nombre: string, codigoSede?: string) {
		try {
			await restaurantClient.createAmbiente({ nombre, codigo_sede: codigoSede });
			taxoLog.info(`Ambiente "${nombre}" creado`, LOG_SOURCE);
			await cargarAmbientes();
		} catch (e) {
			logDbError(e, 'Error al crear ambiente');
			throw e;
		}
	}

	async function crearMesa(ambienteId: number, numero: string, capacidad: number) {
		try {
			await restaurantClient.createMesa({
				ambiente_id: ambienteId,
				numero,
				capacidad
			});
			taxoLog.info(`Mesa "${numero}" creada en el ambiente ${ambienteId}`, LOG_SOURCE);
			await cargarAmbientes();
		} catch (e) {
			logDbError(e, 'Error al crear mesa');
			throw e;
		}
	}

	async function actualizarMesa(mesaId: number, payload: UpdateMesaPayload) {
		try {
			await restaurantClient.updateMesa(mesaId, payload);
			taxoLog.info(`Mesa ${mesaId} actualizada`, LOG_SOURCE);
			await cargarAmbientes();
		} catch (e) {
			logDbError(e, 'Error al actualizar mesa');
			throw e;
		}
	}

	async function eliminarMesa(mesaId: number) {
		try {
			await restaurantClient.deleteMesa(mesaId);
			taxoLog.info(`Mesa ${mesaId} eliminada`, LOG_SOURCE);
			update((s) => ({
				...s,
				mesaSeleccionada: s.mesaSeleccionada?.id === mesaId ? null : s.mesaSeleccionada
			}));
			await cargarAmbientes();
		} catch (e) {
			logDbError(e, 'Error al eliminar mesa');
			throw e;
		}
	}

	return {
		subscribe,
		cargarAmbientes,
		seleccionarMesa,
		crearComanda,
		agregarDetalle,
		cambiarEstadoDetalle,
		cambiarEstadoMesa,
		finalizarComanda,
		crearAmbiente,
		crearMesa,
		actualizarMesa,
		eliminarMesa,
		reset: () =>
			set({
				ambientes: [],
				mesaSeleccionada: null,
				comandaActiva: null,
				loading: false,
				loadingComanda: false
			})
	};
}

export const restaurantStore = createRestaurantStore();
