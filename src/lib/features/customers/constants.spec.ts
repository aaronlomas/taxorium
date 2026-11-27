import { describe, it, expect } from 'vitest';
import { clienteTieneDocumento, esClienteVarios } from './constants';

describe('clienteTieneDocumento', () => {
	it('acepta DNI, RUC y demás documentos reales', () => {
		expect(clienteTieneDocumento('DNI', '12345678')).toBe(true);
		expect(clienteTieneDocumento('1', '12345678')).toBe(true);
		expect(clienteTieneDocumento('RUC', '20123456789')).toBe(true);
		expect(clienteTieneDocumento('Pasaporte', 'AB123456')).toBe(true);
	});

	it('rechaza el marcador de Clientes Varios y los rellenos de ceros', () => {
		expect(clienteTieneDocumento('-', '-')).toBe(false);
		expect(clienteTieneDocumento('0', '0')).toBe(false);
		expect(clienteTieneDocumento('DNI', '00000000')).toBe(false);
		expect(clienteTieneDocumento('DNI', '0')).toBe(false);
		expect(clienteTieneDocumento('DNI', '')).toBe(false);
		expect(clienteTieneDocumento('0', '12345678')).toBe(false);
	});

	it('reconoce al cliente genérico por su número reservado', () => {
		expect(esClienteVarios({ numero_documento: '-' })).toBe(true);
		expect(esClienteVarios({ numero_documento: '12345678' })).toBe(false);
	});
});
