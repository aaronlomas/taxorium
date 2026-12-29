import type { EstadoCpe } from '$lib/features/reports/types';
import { ESTADO_SUNAT } from '$lib/features/vouchers/estadoSunat';

export const DIAS_LIMITE_FACTURA = 3;
export const DIAS_LIMITE_BOLETA = 5;
export const DIAS_AVISO_FACTURA = 2;
export const DIAS_AVISO_BOLETA = 4;
const MS_DIA = 24 * 60 * 60 * 1000;

export type TipoCpePlazo = 'factura' | 'boleta';
export type BadgeVencimientoCpe = 'Sin validez' | 'Observado';

export interface AlertaLimiteEnvio {
	tipo: TipoCpePlazo;
	titulo: string;
	descripcion: string;
	cantidad: number;
}

/** Interpreta la fecha de emisión tal como la devuelve el reporte (ISO o legado). */
export function parseFechaCpe(fecha: string): Date | null {
	const valor = fecha.trim();
	if (!valor) return null;

	const iso = /^(\d{4})-(\d{2})-(\d{2})/.exec(valor);
	if (iso) {
		const date = new Date(Number(iso[1]), Number(iso[2]) - 1, Number(iso[3]));
		return Number.isNaN(date.getTime()) ? null : date;
	}

	const dmy = /^(\d{2})\/(\d{2})\/(\d{4})/.exec(valor);
	if (dmy) {
		const date = new Date(Number(dmy[3]), Number(dmy[2]) - 1, Number(dmy[1]));
		return Number.isNaN(date.getTime()) ? null : date;
	}

	const date = new Date(valor);
	return Number.isNaN(date.getTime()) ? null : date;
}

export function tipoCpePlazo(cpe: EstadoCpe): TipoCpePlazo | null {
	const tipo = cpe.tipo_documento.trim();
	if (tipo === '01') return 'factura';
	if (tipo === '03') return 'boleta';
	return null;
}

/** Factura o boleta pendiente de envío a SUNAT (aún no enviada). */
export function esCpePendienteEnvio(cpe: EstadoCpe): boolean {
	if (cpe.estado_validez === 'anulado' || cpe.estado_sunat !== ESTADO_SUNAT.PENDIENTE) {
		return false;
	}
	return tipoCpePlazo(cpe) !== null;
}

function edadMs(cpe: EstadoCpe, ahora: Date): number | null {
	const emision = parseFechaCpe(cpe.fecha_de_emision);
	if (!emision) return null;
	return ahora.getTime() - emision.getTime();
}

/**
 * Badge de vencimiento cuando ya pasó el plazo SUNAT:
 * - Factura: 3 días -> "Sin validez"
 * - Boleta (no resumen diario): 5 días -> "Observado"
 */
export function badgeVencimientoCpe(
	cpe: EstadoCpe,
	ahora: Date = new Date()
): BadgeVencimientoCpe | null {
	if (!esCpePendienteEnvio(cpe)) return null;
	const edad = edadMs(cpe, ahora);
	if (edad === null) return null;

	const tipo = tipoCpePlazo(cpe);
	if (tipo === 'factura') {
		return edad >= DIAS_LIMITE_FACTURA * MS_DIA ? 'Sin validez' : null;
	}
	if (tipo === 'boleta') {
		return edad >= DIAS_LIMITE_BOLETA * MS_DIA ? 'Observado' : null;
	}
	return null;
}

/**
 * Avisos de límite de envío:
 * - Facturas: desde los 2 días (1 día antes del límite de 3).
 * - Boletas: desde los 4 días (1 día antes del límite de 5).
 * Incluye los que ya superaron el límite para no ocultar el aviso.
 */
export function obtenerAlertasLimiteEnvio(
	cpes: EstadoCpe[],
	ahora: Date = new Date()
): AlertaLimiteEnvio[] {
	let facturas = 0;
	let boletas = 0;

	for (const cpe of cpes) {
		if (!esCpePendienteEnvio(cpe)) continue;
		const edad = edadMs(cpe, ahora);
		if (edad === null) continue;

		const tipo = tipoCpePlazo(cpe);
		if (tipo === 'factura' && edad >= DIAS_AVISO_FACTURA * MS_DIA) facturas += 1;
		if (tipo === 'boleta' && edad >= DIAS_AVISO_BOLETA * MS_DIA) boletas += 1;
	}

	const alertas: AlertaLimiteEnvio[] = [];

	if (facturas > 0) {
		alertas.push({
			tipo: 'factura',
			titulo: 'Límite de envío',
			descripcion: `Tienes ${facturas} ${facturas === 1 ? 'factura' : 'facturas'} sin enviar. Pasando los ${DIAS_LIMITE_FACTURA} días perderán validez ante SUNAT.`,
			cantidad: facturas
		});
	}

	if (boletas > 0) {
		alertas.push({
			tipo: 'boleta',
			titulo: 'Límite de envío',
			descripcion: `Tienes ${boletas} ${boletas === 1 ? 'boleta' : 'boletas'} sin enviar. Pasando los ${DIAS_LIMITE_BOLETA} días se registrarán como observadas`,
			cantidad: boletas
		});
	}

	return alertas;
}
