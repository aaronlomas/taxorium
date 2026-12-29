import { describe, expect, it } from 'vitest';
import type { EstadoCpe } from '$lib/features/reports/types';
import {
	badgeVencimientoCpe,
	esCpePendienteEnvio,
	obtenerAlertasLimiteEnvio,
	parseFechaCpe
} from './cpeAlerts';

function cpe(overrides: Partial<EstadoCpe> = {}): EstadoCpe {
	return {
		id: 1,
		fecha_de_emision: '2026-12-25',
		numero_comprobante: 'F001-00000001',
		cliente: 'CLIENTE',
		total: 10,
		moneda: 'PEN',
		estado_validez: 'registrado',
		estado_sunat: 0,
		codigo_cdr: null,
		descripcion_cdr: null,
		tipo_documento: '01',
		...overrides
	};
}

describe('plazos SUNAT de envío CPE', () => {
	const ahora = new Date(2026, 11, 28, 12, 0, 0);

	it('interpreta fechas ISO y legadas', () => {
		expect(parseFechaCpe('2026-12-25')?.getDate()).toBe(25);
		expect(parseFechaCpe('25/12/2026 10:00')?.getMonth()).toBe(11);
		expect(parseFechaCpe('invalida')).toBeNull();
	});

	it('solo considera facturas y boletas pendientes no anuladas', () => {
		expect(esCpePendienteEnvio(cpe())).toBe(true);
		expect(esCpePendienteEnvio(cpe({ tipo_documento: '03' }))).toBe(true);
		expect(esCpePendienteEnvio(cpe({ estado_sunat: 1 }))).toBe(false); // en proceso
		expect(esCpePendienteEnvio(cpe({ estado_sunat: 2 }))).toBe(false);
		expect(esCpePendienteEnvio(cpe({ estado_sunat: 5 }))).toBe(false); // observado
		expect(esCpePendienteEnvio(cpe({ estado_validez: 'anulado' }))).toBe(false);
		expect(esCpePendienteEnvio(cpe({ tipo_documento: '07' }))).toBe(false);
	});

	it('marca Sin validez cuando la factura supera 3 días', () => {
		expect(badgeVencimientoCpe(cpe({ fecha_de_emision: '2026-12-26' }), ahora)).toBeNull();
		expect(badgeVencimientoCpe(cpe({ fecha_de_emision: '2026-12-25' }), ahora)).toBe('Sin validez');
		expect(
			badgeVencimientoCpe(cpe({ fecha_de_emision: '2026-12-20', estado_sunat: 1 }), ahora)
		).toBeNull();
	});

	it('marca Observado cuando la boleta supera 5 días', () => {
		const boleta = (fecha: string) => cpe({ fecha_de_emision: fecha, tipo_documento: '03' });
		expect(badgeVencimientoCpe(boleta('2026-12-24'), ahora)).toBeNull();
		expect(badgeVencimientoCpe(boleta('2026-12-23'), ahora)).toBe('Observado');
	});

	it('avisa facturas a los 2 días y boletas a los 4 días con el formato esperado', () => {
		expect(obtenerAlertasLimiteEnvio([cpe({ fecha_de_emision: '2026-12-27' })], ahora)).toEqual([]);

		const alertaFactura = obtenerAlertasLimiteEnvio(
			[cpe({ fecha_de_emision: '2026-12-26' })],
			ahora
		);
		expect(alertaFactura).toEqual([
			{
				tipo: 'factura',
				titulo: 'Límite de envío',
				descripcion: 'Tienes 1 factura sin enviar. Pasando los 3 días perderán validez ante SUNAT.',
				cantidad: 1
			}
		]);

		expect(
			obtenerAlertasLimiteEnvio(
				[
					cpe({ id: 1, fecha_de_emision: '2026-12-26' }),
					cpe({ id: 2, fecha_de_emision: '2026-12-25' })
				],
				ahora
			)[0].descripcion
		).toBe('Tienes 2 facturas sin enviar. Pasando los 3 días perderán validez ante SUNAT.');

		const boletaTemprana = cpe({
			fecha_de_emision: '2026-12-25',
			tipo_documento: '03'
		});
		expect(obtenerAlertasLimiteEnvio([boletaTemprana], ahora)).toEqual([]);

		const alertaBoleta = obtenerAlertasLimiteEnvio(
			[
				cpe({ id: 3, fecha_de_emision: '2026-12-24', tipo_documento: '03' }),
				cpe({ id: 4, fecha_de_emision: '2026-12-23', tipo_documento: '03' })
			],
			ahora
		);
		expect(alertaBoleta).toEqual([
			{
				tipo: 'boleta',
				titulo: 'Límite de envío',
				descripcion:
					'Tienes 2 boletas sin enviar. Pasando los 5 días se registrarán como observadas',
				cantidad: 2
			}
		]);
	});

	it('devuelve alertas de factura y boleta por separado cuando ambas están por vencer', () => {
		const alertas = obtenerAlertasLimiteEnvio(
			[
				cpe({ id: 1, fecha_de_emision: '2026-12-26', tipo_documento: '01' }),
				cpe({ id: 2, fecha_de_emision: '2026-12-24', tipo_documento: '03' })
			],
			ahora
		);
		expect(alertas.map((a) => a.tipo)).toEqual(['factura', 'boleta']);
	});
});
