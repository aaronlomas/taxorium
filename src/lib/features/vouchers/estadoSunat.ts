/**
 * Estados SUNAT canónicos de un comprobante (`comprobantes.estado_sunat`).
 *
 * El backend persiste estos mismos códigos numéricos:
 * 0=Pendiente, 1=En proceso, 2=Aceptado, 3=Rechazado, 4=Anulado, 5=Observado.
 */
export const ESTADO_SUNAT = {
	PENDIENTE: 0,
	EN_PROCESO: 1,
	ACEPTADO: 2,
	RECHAZADO: 3,
	ANULADO: 4,
	OBSERVADO: 5
} as const;

export type EstadoSunatCodigo = (typeof ESTADO_SUNAT)[keyof typeof ESTADO_SUNAT];
export type EstadoSunatBadgeVariant = 'basic' | 'info' | 'success' | 'warning' | 'alert';

export interface EstadoSunatInfo {
	codigo: number;
	label: string;
	variant: EstadoSunatBadgeVariant;
}

const INFO: Record<EstadoSunatCodigo, { label: string; variant: EstadoSunatBadgeVariant }> = {
	[ESTADO_SUNAT.PENDIENTE]: { label: 'Pendiente', variant: 'warning' },
	[ESTADO_SUNAT.EN_PROCESO]: { label: 'En proceso', variant: 'info' },
	[ESTADO_SUNAT.ACEPTADO]: { label: 'Aceptado', variant: 'success' },
	[ESTADO_SUNAT.RECHAZADO]: { label: 'Rechazado', variant: 'alert' },
	[ESTADO_SUNAT.ANULADO]: { label: 'Anulado', variant: 'basic' },
	[ESTADO_SUNAT.OBSERVADO]: { label: 'Observado', variant: 'warning' }
};

const TEXTO_A_CODIGO: Record<string, EstadoSunatCodigo> = {
	PENDIENTE: ESTADO_SUNAT.PENDIENTE,
	EN_PROCESO: ESTADO_SUNAT.EN_PROCESO,
	ENPROCESO: ESTADO_SUNAT.EN_PROCESO,
	ENVIADO: ESTADO_SUNAT.EN_PROCESO,
	PROCESANDO: ESTADO_SUNAT.EN_PROCESO,
	ACEPTADO: ESTADO_SUNAT.ACEPTADO,
	ACEPTADA: ESTADO_SUNAT.ACEPTADO,
	RECHAZADO: ESTADO_SUNAT.RECHAZADO,
	RECHAZADA: ESTADO_SUNAT.RECHAZADO,
	ANULADO: ESTADO_SUNAT.ANULADO,
	ANULADA: ESTADO_SUNAT.ANULADO,
	OBSERVADO: ESTADO_SUNAT.OBSERVADO,
	OBSERVADA: ESTADO_SUNAT.OBSERVADO,
	ACEPTADO_CON_OBSERVACION: ESTADO_SUNAT.OBSERVADO,
	ACEPTADO_CON_OBSERVACIONES: ESTADO_SUNAT.OBSERVADO,
	ACEPTADA_CON_OBSERVACION: ESTADO_SUNAT.OBSERVADO,
	ACEPTADA_CON_OBSERVACIONES: ESTADO_SUNAT.OBSERVADO
};

function normalizarTexto(valor: string): string {
	return valor
		.trim()
		.toUpperCase()
		.normalize('NFD')
		.replace(/[\u0300-\u036f]/g, '')
		.replace(/[\s-]+/g, '_');
}

/** Convierte un código numérico o etiqueta textual de estado SUNAT al código canónico. */
export function normalizarEstadoSunat(
	valor: number | string | null | undefined
): EstadoSunatCodigo | null {
	if (valor === null || valor === undefined) return null;
	if (typeof valor === 'number') {
		return Number.isInteger(valor) && valor in INFO ? (valor as EstadoSunatCodigo) : null;
	}

	const texto = normalizarTexto(valor);
	if (texto in TEXTO_A_CODIGO) return TEXTO_A_CODIGO[texto];
	if (!/^-?\d+$/.test(texto)) return null;
	const numero = Number(texto);
	return numero in INFO ? (numero as EstadoSunatCodigo) : null;
}

/** Información visual del estado; devuelve `Desconocido` si el código no está mapeado. */
export function estadoSunatInfo(valor: number | string | null | undefined): EstadoSunatInfo {
	const codigo = normalizarEstadoSunat(valor);
	if (codigo === null) {
		return { codigo: -1, label: 'Desconocido', variant: 'basic' };
	}
	return { codigo, ...INFO[codigo] };
}

/** Estado efectivo considerando que una anulación local manda sobre el estado SUNAT. */
export function estadoSunatEfectivo(
	estadoSunat: number | string | null | undefined,
	estadoValidez?: string | null
): number {
	if (estadoValidez === 'anulado') return ESTADO_SUNAT.ANULADO;
	const codigo = normalizarEstadoSunat(estadoSunat);
	return codigo === null ? -1 : codigo;
}

export function esEstadoAnulado(
	estadoSunat: number | string | null | undefined,
	estadoValidez?: string | null
): boolean {
	return estadoSunatEfectivo(estadoSunat, estadoValidez) === ESTADO_SUNAT.ANULADO;
}

/** Aceptado o aceptado con observaciones: el comprobante ya tiene validez SUNAT. */
export function esEstadoSunatValido(valor: number | string | null | undefined): boolean {
	const codigo = normalizarEstadoSunat(valor);
	return codigo === ESTADO_SUNAT.ACEPTADO || codigo === ESTADO_SUNAT.OBSERVADO;
}

/** Se puede (re)intentar el envío mientras el comprobante no haya sido resuelto por SUNAT. */
export function puedeEnviarASunat(valor: number | string | null | undefined): boolean {
	const codigo = normalizarEstadoSunat(valor);
	return codigo === ESTADO_SUNAT.PENDIENTE || codigo === ESTADO_SUNAT.EN_PROCESO;
}

export interface EstadoSunatRealInfo {
	label: string;
	variant: EstadoSunatBadgeVariant;
	codigo: string;
}

/**
 * Estado real devuelto por SUNAT en el CDR, para badge informativo.
 * Devuelve `null` si el comprobante aún no tiene respuesta CDR o si no hay un
 * estado real que mostrar (por ejemplo, anulaciones locales).
 */
export function estadoSunatReal(
	estadoSunat: number | string | null | undefined,
	codigoCdr: string | null | undefined
): EstadoSunatRealInfo | null {
	const codigo = codigoCdr?.trim() ?? '';
	if (!codigo) return null;

	const estado = normalizarEstadoSunat(estadoSunat);
	if (estado === ESTADO_SUNAT.ACEPTADO && codigo === '0') {
		return { label: 'SUNAT Aceptado', variant: 'success', codigo };
	}
	if (estado === ESTADO_SUNAT.OBSERVADO) {
		return {
			label: codigo === '0' ? 'SUNAT Aceptado con observaciones' : `SUNAT Observado (${codigo})`,
			variant: 'warning',
			codigo
		};
	}
	if (estado === ESTADO_SUNAT.RECHAZADO) {
		return { label: `SUNAT Rechazado (${codigo})`, variant: 'alert', codigo };
	}
	return null;
}

/**
 * Clasifica la respuesta de SUNAT (CDR o estado textual) como estado canónico.
 *
 * - `0`: aceptado.
 * - `98`: aún en proceso.
 * - `4000` en adelante: observación (aceptado con advertencias).
 * - Cualquier otro código: rechazado.
 */
export function clasificarCodigoCdr(codigo: string | number | null | undefined): EstadoSunatCodigo {
	const texto = normalizarTexto(String(codigo ?? ''));
	if (!texto) return ESTADO_SUNAT.PENDIENTE;
	if (texto in TEXTO_A_CODIGO) return TEXTO_A_CODIGO[texto];

	const numero = Number(texto);
	if (!Number.isFinite(numero)) return ESTADO_SUNAT.RECHAZADO;
	if (numero === 0) return ESTADO_SUNAT.ACEPTADO;
	if (numero === 98) return ESTADO_SUNAT.EN_PROCESO;
	if (numero >= 4000) return ESTADO_SUNAT.OBSERVADO;
	return ESTADO_SUNAT.RECHAZADO;
}
