import { describe, expect, it } from 'vitest';
import { parseAccesos, serializeAccesos } from './accesos';

describe('parseAccesos', () => {
	it('devuelve un arreglo vacío cuando no hay accesos', () => {
		expect(parseAccesos(undefined)).toEqual([]);
		expect(parseAccesos(null)).toEqual([]);
		expect(parseAccesos('')).toEqual([]);
	});

	it('parte el CSV y limpia espacios', () => {
		expect(parseAccesos('sales, products ,')).toEqual(['sales', 'products']);
	});
});

describe('serializeAccesos', () => {
	it('devuelve undefined cuando no hay selección', () => {
		expect(serializeAccesos([])).toBeUndefined();
		expect(serializeAccesos(['', '  '])).toBeUndefined();
	});

	it('une la selección en CSV sin duplicar separadores', () => {
		expect(serializeAccesos(['sales', 'products'])).toBe('sales,products');
	});

	it('hace roundtrip con parseAccesos', () => {
		const seleccion = ['sales', 'shop', 'products'];
		expect(parseAccesos(serializeAccesos(seleccion))).toEqual(seleccion);
	});
});
