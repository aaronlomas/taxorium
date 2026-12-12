import { describe, it, expect, vi } from 'vitest';

// Aísla el test de Supabase: `borradorToPrintable` carga el tenant cuando el
// store está vacío. Sin este mock la petición HTTP se cuelga en CI y agota el
// timeout de 5 s.
vi.mock('$lib/features/tenant', () => {
	const state = { tenant: null, loading: false, error: null };
	return {
		tenantStore: {
			subscribe(run: (value: typeof state) => void) {
				run(state);
				return () => {};
			},
			load: vi.fn(async () => null)
		}
	};
});

import {
	borradorToPrintable,
	obtenerEtiquetaTipoBorrador,
	resolverTipoDocumentoCliente
} from '../borradorToPrintable';
import type { Borrador } from '$lib/core/drafts/types';

describe('borradorToPrintable', () => {
	it('asigna correctamente las etiquetas legibles de tipo de documento', () => {
		expect(obtenerEtiquetaTipoBorrador('cotizacion')).toBe('COTIZACIÓN');
		expect(obtenerEtiquetaTipoBorrador('proforma')).toBe('PROFORMA');
		expect(obtenerEtiquetaTipoBorrador('pedido')).toBe('NOTA DE PEDIDO');
		expect(obtenerEtiquetaTipoBorrador('preventa')).toBe('PREVENTA');
		expect(obtenerEtiquetaTipoBorrador('borrador')).toBe('BORRADOR');
	});

	it('resuelve el tipo de documento del cliente según código o longitud', () => {
		expect(resolverTipoDocumentoCliente('6', '20123456789')).toBe('RUC');
		expect(resolverTipoDocumentoCliente('1', '12345678')).toBe('DNI');
		expect(resolverTipoDocumentoCliente(null, '20500123456')).toBe('RUC');
		expect(resolverTipoDocumentoCliente(null, '45678901')).toBe('DNI');
		expect(resolverTipoDocumentoCliente('4', '001234567')).toBe('CARNET EXT.');
		expect(resolverTipoDocumentoCliente(null, null)).toBe('-');
	});

	it('convierte un borrador completo a PrintableInvoiceData en formato A4', async () => {
		const sampleBorrador: Borrador = {
			id: 10,
			codigo_sede: '0000',
			numero: 'COT-0001',
			tipo: 'cotizacion',
			cliente_id: 5,
			cliente_tipo_doc: '6',
			cliente_num_doc: '20601234567',
			cliente_nombre: 'ACME SAC',
			cliente_direccion: 'Av. Industrial 123',
			moneda: 'PEN',
			tipo_cambio: null,
			forma_pago: 'Contado',
			fecha_emision: '2026-11-20',
			fecha_vencimiento: '2026-11-30',
			gravado: 100,
			exonerado: 0,
			inafecto: 0,
			igv: 18,
			total: 118,
			estado: 'pendiente',
			origen_plugin: 'core',
			creado_en: '2026-11-20T10:00:00',
			actualizado_en: '2026-11-20T10:00:00',
			detalles: [
				{
					id: 1,
					borrador_id: 10,
					descripcion: 'Servicio de Consultoría',
					codigo_unidad: 'ZZ',
					cantidad: 1,
					precio_unitario: 100,
					afectacion_venta: '10',
					igv: 18,
					total: 118
				}
			]
		};

		const printable = await borradorToPrintable(sampleBorrador, 'a4');

		expect(printable.formato).toBe('A4');
		expect(printable.tipo_comprobante).toBe('COTIZACIÓN');
		expect(printable.serie_correlativo).toBe('COT-0001');
		expect(printable.empresa.sede).toBe('0000 - Oficina Principal');
		expect(printable.cliente.nombre_o_razon_social).toBe('ACME SAC');
		expect(printable.cliente.tipo_doc).toBe('RUC');
		expect(printable.cliente.num_doc).toBe('20601234567');
		expect(printable.cliente.direccion).toBe('Av. Industrial 123');
		expect(printable.items).toHaveLength(1);
		expect(printable.items[0].descripcion).toBe('Servicio de Consultoría');
		expect(printable.items[0].unidad).toBe('ZZ');
		expect(printable.totales.total).toBe(118);
		expect(printable.totales.gravado).toBe(100);
		expect(printable.totales.igv).toBe(18);
		expect(printable.totales.moneda).toBe('PEN');
		expect(printable.resolucion_sunat).toContain('sin valor tributario');
		expect(printable.hash_cpe).toBeUndefined();
		expect(printable.qr_code_data).toBeUndefined();
	});

	it('convierte un borrador a formato Ticket (80mm) con fallback de items', async () => {
		const sampleBorrador: Borrador = {
			id: 20,
			codigo_sede: '0000',
			numero: 'PED-0005',
			tipo: 'pedido',
			cliente_nombre: 'JUAN PEREZ',
			cliente_num_doc: '45678901',
			moneda: 'PEN',
			forma_pago: 'Contado',
			fecha_emision: '2026-11-20',
			gravado: 50,
			exonerado: 0,
			inafecto: 0,
			igv: 9,
			total: 59,
			estado: 'aprobado',
			origen_plugin: 'core',
			creado_en: '2026-11-20T10:00:00',
			actualizado_en: '2026-11-20T10:00:00'
		};

		const printable = await borradorToPrintable(sampleBorrador, 'ticket80mm');

		expect(printable.formato).toBe('TICKET');
		expect(printable.tipo_comprobante).toBe('NOTA DE PEDIDO');
		expect(printable.serie_correlativo).toBe('PED-0005');
		expect(printable.items).toHaveLength(1);
		expect(printable.items[0].descripcion).toContain('PED-0005');
		expect(printable.items[0].total).toBe(59);
		expect(printable.estado_pago).toBe('Aprobado');
	});
});
