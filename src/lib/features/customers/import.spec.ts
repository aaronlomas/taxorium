import { describe, expect, it } from 'vitest';
import { buildCustomerImportPayload, resolveCustomerDocumentType } from './import';

describe('customer import helpers', () => {
	it('resuelve tipos de documento válidos', () => {
		expect(resolveCustomerDocumentType('DNI')).toBe('DNI');
		expect(resolveCustomerDocumentType('ruc')).toBe('RUC');
		expect(resolveCustomerDocumentType('carné de extranjería')).toBe('CE');
		expect(resolveCustomerDocumentType('pasaporte')).toBe('PASAPORTE');
	});

	it('construye un payload válido a partir de una fila', () => {
		const payload = buildCustomerImportPayload({
			tipo_documento: 'DNI',
			numero_documento: '12345678',
			nombre: 'Ana López',
			direccion: 'Calle Falsa 123',
			telefono: '987654321',
			correo: 'ana@example.com'
		});

		expect(payload).toMatchObject({
			tipo_documento: 'DNI',
			numero_documento: '12345678',
			nombre: 'Ana López',
			pais: 'PERU',
			direccion: 'Calle Falsa 123',
			telefono: '987654321',
			correo: 'ana@example.com'
		});
	});
});
