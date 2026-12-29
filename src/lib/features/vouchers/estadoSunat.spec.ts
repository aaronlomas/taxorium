import { describe, expect, it } from 'vitest';
import {
	clasificarCodigoCdr,
	ESTADO_SUNAT,
	estadoSunatEfectivo,
	estadoSunatInfo,
	estadoSunatReal,
	esEstadoSunatValido,
	normalizarEstadoSunat,
	puedeEnviarASunat
} from './estadoSunat';

describe('estados SUNAT de comprobantes', () => {
	it('reconoce los cinco estados SUNAT y la anulación local', () => {
		expect(normalizarEstadoSunat(0)).toBe(ESTADO_SUNAT.PENDIENTE);
		expect(normalizarEstadoSunat(1)).toBe(ESTADO_SUNAT.EN_PROCESO);
		expect(normalizarEstadoSunat(2)).toBe(ESTADO_SUNAT.ACEPTADO);
		expect(normalizarEstadoSunat(3)).toBe(ESTADO_SUNAT.RECHAZADO);
		expect(normalizarEstadoSunat(4)).toBe(ESTADO_SUNAT.ANULADO);
		expect(normalizarEstadoSunat(5)).toBe(ESTADO_SUNAT.OBSERVADO);
		expect(normalizarEstadoSunat(99)).toBeNull();
	});

	it('acepta etiquetas textuales de SUNAT', () => {
		expect(normalizarEstadoSunat('PENDIENTE')).toBe(ESTADO_SUNAT.PENDIENTE);
		expect(normalizarEstadoSunat('EN PROCESO')).toBe(ESTADO_SUNAT.EN_PROCESO);
		expect(normalizarEstadoSunat('Aceptado')).toBe(ESTADO_SUNAT.ACEPTADO);
		expect(normalizarEstadoSunat('OBSERVADO')).toBe(ESTADO_SUNAT.OBSERVADO);
		expect(normalizarEstadoSunat('ACEPTADO CON OBSERVACIONES')).toBe(ESTADO_SUNAT.OBSERVADO);
		expect(normalizarEstadoSunat('RECHAZADO')).toBe(ESTADO_SUNAT.RECHAZADO);
	});

	it('muestra una etiqueta legible para cada estado', () => {
		expect(estadoSunatInfo(0).label).toBe('Pendiente');
		expect(estadoSunatInfo(1).label).toBe('En proceso');
		expect(estadoSunatInfo(2).label).toBe('Aceptado');
		expect(estadoSunatInfo(5).label).toBe('Observado');
		expect(estadoSunatInfo(3).label).toBe('Rechazado');
		expect(estadoSunatInfo(4).label).toBe('Anulado');
		expect(estadoSunatInfo(99).label).toBe('Desconocido');
	});

	it('considera la anulación local por encima del estado SUNAT', () => {
		expect(estadoSunatEfectivo(2, 'anulado')).toBe(ESTADO_SUNAT.ANULADO);
		expect(estadoSunatEfectivo(5, 'aceptado')).toBe(ESTADO_SUNAT.OBSERVADO);
	});

	it('solo aceptado y observado tienen validez SUNAT', () => {
		expect(esEstadoSunatValido(2)).toBe(true);
		expect(esEstadoSunatValido(5)).toBe(true);
		expect(esEstadoSunatValido(0)).toBe(false);
		expect(esEstadoSunatValido(1)).toBe(false);
		expect(esEstadoSunatValido(3)).toBe(false);
	});

	it('permite emitir o reintentar mientras esté pendiente o en proceso', () => {
		expect(puedeEnviarASunat(0)).toBe(true);
		expect(puedeEnviarASunat(1)).toBe(true);
		expect(puedeEnviarASunat(2)).toBe(false);
		expect(puedeEnviarASunat(3)).toBe(false);
		expect(puedeEnviarASunat(5)).toBe(false);
	});

	it('clasifica códigos CDR y etiquetas de SUNAT', () => {
		expect(clasificarCodigoCdr('0')).toBe(ESTADO_SUNAT.ACEPTADO);
		expect(clasificarCodigoCdr('4000')).toBe(ESTADO_SUNAT.OBSERVADO);
		expect(clasificarCodigoCdr('4093')).toBe(ESTADO_SUNAT.OBSERVADO);
		expect(clasificarCodigoCdr('2335')).toBe(ESTADO_SUNAT.RECHAZADO);
		expect(clasificarCodigoCdr('98')).toBe(ESTADO_SUNAT.EN_PROCESO);
		expect(clasificarCodigoCdr('EN PROCESO')).toBe(ESTADO_SUNAT.EN_PROCESO);
		expect(clasificarCodigoCdr('')).toBe(ESTADO_SUNAT.PENDIENTE);
	});

	it('describe el estado real devuelto por SUNAT en el CDR', () => {
		expect(estadoSunatReal(ESTADO_SUNAT.PENDIENTE, null)).toBeNull();
		expect(estadoSunatReal(ESTADO_SUNAT.ACEPTADO, '0')?.label).toBe('SUNAT Aceptado');
		expect(estadoSunatReal(ESTADO_SUNAT.OBSERVADO, '0')?.label).toBe(
			'SUNAT Aceptado con observaciones'
		);
		expect(estadoSunatReal(ESTADO_SUNAT.OBSERVADO, '4012')?.label).toBe('SUNAT Observado (4012)');
		expect(estadoSunatReal(ESTADO_SUNAT.RECHAZADO, '2335')?.label).toBe('SUNAT Rechazado (2335)');
		expect(estadoSunatReal(ESTADO_SUNAT.RECHAZADO, '1079')?.variant).toBe('alert');
	});
});
