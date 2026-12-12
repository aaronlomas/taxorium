import { describe, it, expect } from 'vitest';
import {
	buildInvoiceQrString,
	buildSunatQrString,
	extractDigestValue,
	tipoComprobanteCodigo,
	tipoDocumentoAdquirenteCodigo
} from '../invoice/invoiceQr';
import type { PrintableInvoiceData } from '../invoice/invoiceTypes';

function base(overrides: Partial<PrintableInvoiceData> = {}): PrintableInvoiceData {
	return {
		tipo_comprobante: 'Factura Electrónica',
		serie_correlativo: 'F001-00000123',
		fecha_emision: '2026-11-04 14:30:00',
		empresa: {
			ruc: '20123456789',
			razon_social: 'MI EMPRESA S.A.C.',
			direccion: 'Av. Lima 123',
			ubigeo: '150101'
		},
		cliente: {
			tipo_doc: 'RUC',
			num_doc: '20987654321',
			nombre_o_razon_social: 'CLIENTE S.R.L.'
		},
		items: [],
		totales: { moneda: 'PEN', gravado: 200, igv: 36, total: 236 },
		hash_cpe: 'ABCDEFGHIJKLMNOPQRSTUVWXYZ1234567890',
		...overrides
	};
}

describe('buildInvoiceQrString', () => {
	it('arma la cadena de factura en el orden exacto de SUNAT', () => {
		expect(buildInvoiceQrString(base())).toBe(
			'20123456789|01|F001|00000123|36.00|236.00|2026-11-04|6|20987654321|ABCDEFGHIJKLMNOPQRSTUVWXYZ12'
		);
	});

	it('convierte la fecha DD/MM/AAAA a YYYY-MM-DD y usa el código de boleta', () => {
		const qr = buildInvoiceQrString(
			base({
				tipo_comprobante: 'Boleta de Venta Electrónica',
				serie_correlativo: 'B001-00000456',
				fecha_emision: '25/10/2023 15:00:00',
				cliente: { tipo_doc: 'DNI', num_doc: '76543210', nombre_o_razon_social: 'JUAN PEREZ' },
				totales: { moneda: 'PEN', gravado: 21.19, igv: 3.81, total: 25 }
			})
		);

		expect(qr).toBe(
			'20123456789|03|B001|00000456|3.81|25.00|2023-10-25|1|76543210|ABCDEFGHIJKLMNOPQRSTUVWXYZ12'
		);
	});

	it('envía 0.00 de IGV cuando la operación es exonerada o inafecta', () => {
		const qr = buildInvoiceQrString(
			base({
				totales: { moneda: 'PEN', gravado: 0, igv: 0, exonerado: 118, total: 118 }
			})
		);

		expect(qr.split('|')[4]).toBe('0.00');
		expect(qr.split('|')[5]).toBe('118.00');
	});

	it('usa tipo 0 y número vacío para boletas sin cliente identificado', () => {
		const qr = buildInvoiceQrString(
			base({
				tipo_comprobante: 'Boleta de Venta Electrónica',
				cliente: { tipo_doc: 'DNI', num_doc: '00000000', nombre_o_razon_social: 'VARIOS' }
			})
		);

		expect(qr.split('|').slice(7)).toEqual(['0', '', 'ABCDEFGHIJKLMNOPQRSTUVWXYZ12']);
	});

	it('usa tipo 0 y número vacío para Clientes Varios', () => {
		const qr = buildInvoiceQrString(
			base({
				tipo_comprobante: 'Boleta de Venta Electrónica',
				cliente: { tipo_doc: '-', num_doc: '-', nombre_o_razon_social: 'CLIENTES VARIOS' }
			})
		);

		expect(qr.split('|').slice(7)).toEqual(['0', '', 'ABCDEFGHIJKLMNOPQRSTUVWXYZ12']);
	});

	it('detecta notas de crédito y débito aunque la serie empiece con F o B', () => {
		expect(tipoComprobanteCodigo('Nota de Crédito Electrónica', 'FC01')).toBe('07');
		expect(tipoComprobanteCodigo('Nota de Débito Electrónica', 'BC01')).toBe('08');
		expect(tipoComprobanteCodigo('', 'FC01')).toBe('07');
		expect(tipoComprobanteCodigo('', 'FD01')).toBe('08');
	});

	it('mapea los tipos de documento del adquirente al catálogo 06', () => {
		expect(tipoDocumentoAdquirenteCodigo('RUC')).toBe('6');
		expect(tipoDocumentoAdquirenteCodigo('DNI')).toBe('1');
		expect(tipoDocumentoAdquirenteCodigo('RUC Ext.')).toBe('4');
		expect(tipoDocumentoAdquirenteCodigo('CE')).toBe('4');
		expect(tipoDocumentoAdquirenteCodigo('Pasaporte')).toBe('7');
		expect(tipoDocumentoAdquirenteCodigo('-')).toBe('0');
	});
});

describe('extractDigestValue', () => {
	it('extrae el DigestValue aunque tenga prefijo o atributos', () => {
		expect(extractDigestValue('<ds:DigestValue Id="x">  ABC123==  </ds:DigestValue>')).toBe(
			'ABC123=='
		);
		expect(extractDigestValue('<xml>sin firma</xml>')).toBe('');
	});
});

describe('buildSunatQrString', () => {
	it('limita el hash a 28 caracteres y sanea los pipes', () => {
		const qr = buildSunatQrString({
			rucEmisor: '20123456789',
			tipoComprobante: '01',
			serie: 'F|001',
			numero: '00000001',
			totalIgv: 18,
			totalVenta: 118,
			fechaEmision: '2026-11-04',
			tipoDocAdquirente: '6',
			numDocAdquirente: '20987654321',
			hashFirma: 'ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789'
		});

		expect(qr.split('|')[2]).toBe('F001');
		expect(qr.endsWith('ABCDEFGHIJKLMNOPQRSTUVWXYZ01')).toBe(true);
	});
});
