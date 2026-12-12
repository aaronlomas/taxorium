import { writable } from 'svelte/store';

/**
 * Contexto compartido de una venta en curso.
 * `SalesPanel` publica aquí la configuración seleccionada (tipo de comprobante,
 * cliente, serie, moneda, etc.) y `VoucherModal` la consume para generar el
 * comprobante (factura/boleta).
 */
export interface VoucherCuotaConfig {
	numero: number;
	monto: number;
	fecha_vencimiento: string;
}

export interface VoucherConfig {
	tipoComprobante: string;
	clienteId: number | '';
	serie: string;
	establecimiento: string;
	tipoOperacion: string;
	moneda: string;
	tipoPago: string;
	medioPago: string;
	medioPagoLabel: string;
	fechaEmision: string;
	fechaVencimiento: string;
	infoAdicional: string;
	ordenCompra: string;
	tipoCambio: string;
	montoRecibido: string;
	/** Número de cuotas cuando la venta es al crédito */
	numeroCuotas?: number;
	/** Frecuencia para generar cuotas al crédito */
	frecuenciaCuotas?: 'diaria' | 'semanal' | 'quincenal' | 'mensual';
	/** Cronograma de cuotas generado para venta al crédito */
	cuotasCredito?: VoucherCuotaConfig[];
	/** Monto de pago inicial en caso de crédito con cuota inicial */
	pagoInicialCredito?: string;
}

export const DEFAULT_VOUCHER_CONFIG: VoucherConfig = {
	tipoComprobante: '01',
	clienteId: '',
	serie: 'F001',
	establecimiento: '0000',
	tipoOperacion: '0101',
	moneda: 'PEN',
	tipoPago: 'Contado',
	medioPago: '008',
	medioPagoLabel: 'Efectivo',
	fechaEmision: '',
	fechaVencimiento: '',
	infoAdicional: '',
	ordenCompra: '',
	tipoCambio: '',
	montoRecibido: '0',
	numeroCuotas: 1,
	frecuenciaCuotas: 'mensual',
	cuotasCredito: [],
	pagoInicialCredito: '0'
};

/**
 * Indica si el usuario eligió manualmente la fecha de vencimiento de una venta
 * al crédito. La fecha puede venir precalculada por el cronograma de cuotas,
 * pero se pide una confirmación explícita antes de emitir el comprobante.
 */
export const vencimientoCreditoConfirmado = writable(false);

function createVoucherConfigStore() {
	const { subscribe, set, update } = writable<VoucherConfig>({ ...DEFAULT_VOUCHER_CONFIG });

	return {
		subscribe,
		set,
		update,
		updateField: <K extends keyof VoucherConfig>(key: K, value: VoucherConfig[K]) =>
			update((c) => ({ ...c, [key]: value })),
		reset: () => {
			set({ ...DEFAULT_VOUCHER_CONFIG });
			// Cada venta nueva exige revisar de nuevo el vencimiento del crédito.
			vencimientoCreditoConfirmado.set(false);
		}
	};
}

export const voucherConfigStore = createVoucherConfigStore();

/**
 * Correlativos de sesión por serie (B001, F001...).
 * La numeración principal proviene de la tabla `series` de la BD (visible en
 * el VoucherModal); aquí solo se mantiene como respaldo por si la BD no está
 * disponible.
 */
const correlativos = new Map<string, number>();

export function nextCorrelativo(serie: string): number {
	const siguiente = (correlativos.get(serie) ?? 0) + 1;
	correlativos.set(serie, siguiente);
	return siguiente;
}

/** Formatea una fecha ISO o DD/MM/AAAA a DD/MM/AAAA para documentos impresos. */
export function formatFecha(value?: string): string {
	if (!value) return '';
	const soloFecha = value.trim().split(' ')[0];
	if (/^\d{2}\/\d{2}\/\d{4}$/.test(soloFecha)) return soloFecha;
	const date = parseFecha(soloFecha);
	if (!date) return value;
	const dd = String(date.getDate()).padStart(2, '0');
	const mm = String(date.getMonth() + 1).padStart(2, '0');
	return `${dd}/${mm}/${date.getFullYear()}`;
}

/** Normaliza una fecha ISO o DD/MM/AAAA a ISO 8601 (`YYYY-MM-DD`). */
export function toIsoFecha(value?: string): string {
	if (!value) return '';
	const soloFecha = value.trim().split(' ')[0];
	if (/^\d{4}-\d{2}-\d{2}$/.test(soloFecha)) return soloFecha;
	const slash = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(soloFecha);
	if (slash) {
		const [, d, m, y] = slash;
		return `${y}-${m.padStart(2, '0')}-${d.padStart(2, '0')}`;
	}
	const date = parseFecha(soloFecha);
	if (!date) return soloFecha;
	const dd = String(date.getDate()).padStart(2, '0');
	const mm = String(date.getMonth() + 1).padStart(2, '0');
	return `${date.getFullYear()}-${mm}-${dd}`;
}

/** Normaliza una fecha (y hora opcional) a `YYYY-MM-DD HH:MM` para la BD. */
export function toIsoFechaHora(value?: string, hora?: string): string {
	const fecha = toIsoFecha(value);
	if (!fecha) return '';
	const horaNormalizada = (hora ?? value?.trim().split(' ')[1] ?? '').slice(0, 5);
	return horaNormalizada ? `${fecha} ${horaNormalizada}` : fecha;
}

/** Parsea una fecha ISO o DD/MM/AAAA a Date (o null si no es válida). */
export function parseFecha(value?: string): Date | null {
	if (!value) return null;
	const soloFecha = value.trim().split(' ')[0];
	const slash = /^(\d{1,2})\/(\d{1,2})\/(\d{4})$/.exec(soloFecha);
	if (slash) {
		const [_, d, m, y] = slash;
		return new Date(+y, +m - 1, +d);
	}
	const dash = /^(\d{4})-(\d{2})-(\d{2})/.exec(soloFecha);
	if (dash) {
		const [_, y, m, d] = dash;
		return new Date(+y, +m - 1, +d);
	}
	const date = new Date(value);
	return isNaN(date.getTime()) ? null : date;
}
