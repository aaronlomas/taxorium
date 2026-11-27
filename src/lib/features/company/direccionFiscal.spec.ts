import { describe, expect, it } from 'vitest';
import { formatearDireccionFiscal } from './direccionFiscal';

describe('formatearDireccionFiscal', () => {
	it('incluye vía, distrito, provincia y departamento', () => {
		expect(
			formatearDireccionFiscal({
				direccion: 'Av. Javier Prado #123',
				distrito: 'San Isidro',
				provincia: 'Lima',
				departamento: 'Lima'
			})
		).toBe('Av. Javier Prado #123, San Isidro, Lima - Lima');
	});

	it('no duplica niveles geográficos ya presentes en la vía', () => {
		expect(
			formatearDireccionFiscal({
				direccion: 'Av. Lima 123, San Isidro',
				distrito: 'San Isidro',
				provincia: 'Lima',
				departamento: 'Lima'
			})
		).toBe('Av. Lima 123, San Isidro');
	});

	it('devuelve una cadena vacía si no hay vía', () => {
		expect(
			formatearDireccionFiscal({
				direccion: '',
				distrito: 'San Isidro',
				provincia: 'Lima',
				departamento: 'Lima'
			})
		).toBe('');
	});

	it('funciona con tenants incompletos (datos anteriores)', () => {
		expect(
			formatearDireccionFiscal({
				direccion: 'Av. Javier Prado #123',
				distrito: null,
				provincia: null,
				departamento: 'Lima'
			})
		).toBe('Av. Javier Prado #123, Lima');
	});
});
