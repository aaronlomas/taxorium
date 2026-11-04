import { writable } from 'svelte/store';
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
	error: string | null;
}

function createRestaurantStore() {
	const { subscribe, update, set } = writable<RestaurantState>({
		ambientes: [],
		mesaSeleccionada: null,
		comandaActiva: null,
		loading: false,
		loadingComanda: false,
		error: null
	});

	async function cargarAmbientes() {
		update((s) => ({ ...s, loading: true, error: null }));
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
			update((s) => ({
				...s,
				loading: false,
				error: e instanceof Error ? e.message : 'Error al cargar ambientes'
			}));
		}
	}

	async function seleccionarMesa(mesa: Mesa | null) {
		if (!mesa) {
			update((s) => ({ ...s, mesaSeleccionada: null, comandaActiva: null }));
			return;
		}

		update((s) => ({ ...s, mesaSeleccionada: mesa, loadingComanda: true, error: null }));
		try {
			const comanda = await restaurantClient.getComandaActiva(mesa.id);
			update((s) => ({ ...s, comandaActiva: comanda, loadingComanda: false }));
		} catch (e) {
			update((s) => ({
				...s,
				loadingComanda: false,
				error: e instanceof Error ? e.message : 'Error al obtener comanda'
			}));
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
			return { ...s, loadingComanda: true, error: null };
		});

		if (!currentMesa) {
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

			// Actualizar estado local y recargar mesas
			update((s) => ({ ...s, comandaActiva: comanda, loadingComanda: false }));
			await cargarAmbientes();
			return comanda;
		} catch (e) {
			update((s) => ({
				...s,
				loadingComanda: false,
				error: e instanceof Error ? e.message : 'Error al crear comanda'
			}));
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
			update((s) => ({
				...s,
				error: e instanceof Error ? e.message : 'Error al agregar producto'
			}));
			throw e;
		}
	}

	async function cambiarEstadoDetalle(detalleId: number, estado: DetalleEstado) {
		try {
			const actualizado = await restaurantClient.updateDetalleEstado(detalleId, { estado });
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
			update((s) => ({
				...s,
				error: e instanceof Error ? e.message : 'Error al actualizar estado del producto'
			}));
			throw e;
		}
	}

	async function cambiarEstadoMesa(mesaId: number, estado: MesaEstado) {
		try {
			await restaurantClient.updateMesaEstado(mesaId, { estado });
			await cargarAmbientes();
		} catch (e) {
			update((s) => ({
				...s,
				error: e instanceof Error ? e.message : 'Error al actualizar estado de la mesa'
			}));
			throw e;
		}
	}

	async function finalizarComanda(comprobanteId?: number | null, limpiarMesa: boolean = false) {
		let currentComanda: Comanda | null = null;
		update((s) => {
			currentComanda = s.comandaActiva;
			return { ...s, loadingComanda: true, error: null };
		});

		if (!currentComanda) {
			throw new Error('No hay comanda activa para finalizar');
		}

		try {
			await restaurantClient.finalizarComanda((currentComanda as Comanda).id, {
				comprobante_id: comprobanteId ?? null,
				limpiar_mesa: limpiarMesa
			});

			update((s) => ({
				...s,
				comandaActiva: null,
				mesaSeleccionada: null,
				loadingComanda: false
			}));
			await cargarAmbientes();
		} catch (e) {
			update((s) => ({
				...s,
				loadingComanda: false,
				error: e instanceof Error ? e.message : 'Error al finalizar comanda'
			}));
			throw e;
		}
	}

	async function crearAmbiente(nombre: string, codigoSede?: string) {
		try {
			await restaurantClient.createAmbiente({ nombre, codigo_sede: codigoSede });
			await cargarAmbientes();
		} catch (e) {
			update((s) => ({
				...s,
				error: e instanceof Error ? e.message : 'Error al crear ambiente'
			}));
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
			await cargarAmbientes();
		} catch (e) {
			update((s) => ({
				...s,
				error: e instanceof Error ? e.message : 'Error al crear mesa'
			}));
			throw e;
		}
	}

	async function actualizarMesa(mesaId: number, payload: UpdateMesaPayload) {
		try {
			await restaurantClient.updateMesa(mesaId, payload);
			await cargarAmbientes();
		} catch (e) {
			update((s) => ({
				...s,
				error: e instanceof Error ? e.message : 'Error al actualizar mesa'
			}));
			throw e;
		}
	}

	async function eliminarMesa(mesaId: number) {
		try {
			await restaurantClient.deleteMesa(mesaId);
			update((s) => ({
				...s,
				mesaSeleccionada: s.mesaSeleccionada?.id === mesaId ? null : s.mesaSeleccionada
			}));
			await cargarAmbientes();
		} catch (e) {
			update((s) => ({
				...s,
				error: e instanceof Error ? e.message : 'Error al eliminar mesa'
			}));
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
				loadingComanda: false,
				error: null
			})
	};
}

export const restaurantStore = createRestaurantStore();
