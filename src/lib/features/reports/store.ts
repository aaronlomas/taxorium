import { writable } from 'svelte/store';
import { reportsClient } from './api';
import type {
	VentasPeriodo,
	TopProducto,
	EstadoCpe,
	RegistroVentasSire,
	AgrupacionPeriodo
} from './types';

// ── Ventas por período ────────────────────────────────────────────────────────

function createVentasPeriodoStore() {
	const { subscribe, set } = writable<VentasPeriodo[]>([]);

	return {
		subscribe,
		load: async (
			fechaInicio?: string,
			fechaFin?: string,
			agrupacion: AgrupacionPeriodo = 'mes'
		) => {
			try {
				const data = await reportsClient.getVentasPeriodo(fechaInicio, fechaFin, agrupacion);
				set(data);
			} catch (e) {
				console.error('Error cargando ventas por período:', e);
			}
		}
	};
}

// ── Top productos ─────────────────────────────────────────────────────────────

function createTopProductosStore() {
	const { subscribe, set } = writable<TopProducto[]>([]);

	return {
		subscribe,
		load: async (fechaInicio?: string, fechaFin?: string, limite = 20) => {
			try {
				const data = await reportsClient.getTopProductos(fechaInicio, fechaFin, limite);
				set(data);
			} catch (e) {
				console.error('Error cargando top productos:', e);
			}
		}
	};
}

// ── Estado CPE / SUNAT ────────────────────────────────────────────────────────

function createEstadoCpeStore() {
	const { subscribe, set } = writable<EstadoCpe[]>([]);

	return {
		subscribe,
		load: async (fechaInicio?: string, fechaFin?: string) => {
			try {
				const data = await reportsClient.getEstadoCpe(fechaInicio, fechaFin);
				set(data);
			} catch (e) {
				console.error('Error cargando estado CPE:', e);
			}
		}
	};
}

// ── Registro de Ventas SIRE ───────────────────────────────────────────────────

function createSireStore() {
	const { subscribe, set } = writable<RegistroVentasSire[]>([]);

	return {
		subscribe,
		load: async (fechaInicio?: string, fechaFin?: string) => {
			try {
				const data = await reportsClient.getRegistroVentasSire(fechaInicio, fechaFin);
				set(data);
			} catch (e) {
				console.error('Error cargando registro de ventas SIRE:', e);
			}
		}
	};
}

// ── Ventas por Método de Pago ─────────────────────────────────────────────────

function createVentasMetodoPagoStore() {
	const { subscribe, set } = writable<import('./types').VentasMetodoPago[]>([]);

	return {
		subscribe,
		load: async (fechaInicio?: string, fechaFin?: string) => {
			try {
				const data = await reportsClient.getVentasMetodoPago(fechaInicio, fechaFin);
				set(data);
			} catch (e) {
				console.error('Error cargando ventas por método de pago:', e);
			}
		}
	};
}

// ── Comprobantes Anulados y Sustento ──────────────────────────────────────────

function createAnulacionesCpeStore() {
	const { subscribe, set } = writable<import('./types').AnulacionCpe[]>([]);

	return {
		subscribe,
		load: async (fechaInicio?: string, fechaFin?: string) => {
			try {
				const data = await reportsClient.getAnulacionesCpe(fechaInicio, fechaFin);
				set(data);
			} catch (e) {
				console.error('Error cargando auditoría de comprobantes anulados:', e);
			}
		}
	};
}

// ── Auditoría de Stock vs Ventas ─────────────────────────────────────────────

function createAuditoriaStockStore() {
	const { subscribe, set } = writable<import('./types').AuditoriaStock[]>([]);

	return {
		subscribe,
		load: async (fechaInicio?: string, fechaFin?: string) => {
			try {
				const data = await reportsClient.getAuditoriaStock(fechaInicio, fechaFin);
				set(data);
			} catch (e) {
				console.error('Error cargando auditoría de consistencia de stock:', e);
			}
		}
	};
}

// ── Rotación de Existencias en Kardex ─────────────────────────────────────────

function createRotacionKardexStore() {
	const { subscribe, set } = writable<import('./types').RotacionKardex[]>([]);

	return {
		subscribe,
		load: async (fechaInicio?: string, fechaFin?: string) => {
			try {
				const data = await reportsClient.getRotacionKardex(fechaInicio, fechaFin);
				set(data);
			} catch (e) {
				console.error('Error cargando rotación de existencias:', e);
			}
		}
	};
}

export const ventasPeriodoStore = createVentasPeriodoStore();
export const topProductosStore = createTopProductosStore();
export const estadoCpeStore = createEstadoCpeStore();
export const sireStore = createSireStore();
export const ventasMetodoPagoStore = createVentasMetodoPagoStore();
export const anulacionesCpeStore = createAnulacionesCpeStore();
export const auditoriaStockStore = createAuditoriaStockStore();
export const rotacionKardexStore = createRotacionKardexStore();
