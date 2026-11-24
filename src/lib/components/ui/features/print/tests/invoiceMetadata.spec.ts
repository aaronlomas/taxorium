import { describe, expect, it } from 'vitest';
import type { PrintableInvoiceData, InvoiceMetadataItem } from '../index';
import {
	InvoiceTemplate,
	InvoiceHeaderView,
	InvoiceCustomerInfo,
	InvoiceItemsTable,
	InvoiceTotals,
	InvoiceFooter,
	VoucherPreviewModal
} from '../index';

describe('print feature modular exports and metadata support', () => {
	it('exports all modular invoice components', () => {
		expect(InvoiceTemplate).toBeDefined();
		expect(InvoiceHeaderView).toBeDefined();
		expect(InvoiceCustomerInfo).toBeDefined();
		expect(InvoiceItemsTable).toBeDefined();
		expect(InvoiceTotals).toBeDefined();
		expect(InvoiceFooter).toBeDefined();
		expect(VoucherPreviewModal).toBeDefined();
	});

	it('supports restaurant metadata (MESA, MOZO) in PrintableInvoiceData', () => {
		const metadata: InvoiceMetadataItem[] = [
			{ label: 'MESA', value: '#2' },
			{ label: 'MOZO', value: 'Mozo 1' }
		];

		const invoiceData: PrintableInvoiceData = {
			formato: 'TICKET',
			tipo_comprobante: 'BOLETA DE VENTA ELECTRÓNICA',
			serie_correlativo: 'B001-00000001',
			fecha_emision: '2026-11-21 17:00',
			empresa: {
				ruc: '20123456789',
				razon_social: 'RESTAURANTE EL BUEN GUSTO',
				direccion: 'Av. Las Flores 123',
				ubigeo: '150101'
			},
			cliente: {
				tipo_doc: 'DNI',
				num_doc: '12345678',
				nombre_o_razon_social: 'JUAN PÉREZ'
			},
			items: [
				{
					cantidad: 1,
					unidad: 'NIU',
					descripcion: 'Lomo Saltado',
					precio_unitario: 35.0,
					total: 35.0
				}
			],
			totales: {
				moneda: 'PEN',
				gravado: 29.66,
				igv: 5.34,
				total: 35.0,
				total_letras: 'TREINTA Y CINCO Y 00/100 SOLES'
			},
			metadatos: metadata
		};

		expect(invoiceData.metadatos).toHaveLength(2);
		expect(invoiceData.metadatos?.[0]).toEqual({ label: 'MESA', value: '#2' });
		expect(invoiceData.metadatos?.[1]).toEqual({ label: 'MOZO', value: 'Mozo 1' });
	});
});

