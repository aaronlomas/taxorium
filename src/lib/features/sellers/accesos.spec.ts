import { describe, expect, it } from 'vitest';
import { parseAccesos, permiteAcceso, serializeAccesos } from './accesos';

describe('parseAccesos', () => {
	it('devuelve un arreglo vacío cuando no hay accesos', () => {
		expect(parseAccesos(undefined)).toEqual([]);
		expect(parseAccesos(null)).toEqual([]);
		expect(parseAccesos('')).toEqual([]);
	});

	it('parte el CSV y limpia espacios', () => {
		expect(parseAccesos('sales, products ,')).toEqual(['sales', 'products']);
	});

	it('normaliza mayúsculas y elimina duplicados', () => {
		expect(parseAccesos('Sales,sales,SHOP')).toEqual(['sales', 'shop']);
	});

	it('tolera arreglos JSON guardados por versiones anteriores', () => {
		expect(parseAccesos('["sales","products",""]')).toEqual(['sales', 'products']);
	});

	it('si el texto empieza con corchete pero no es JSON válido, lo trata como CSV', () => {
		expect(parseAccesos('[sales],products')).toEqual(['[sales]', 'products']);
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

	it('normaliza y deduplica la selección', () => {
		expect(serializeAccesos(['Sales', 'sales', ' products '])).toBe('sales,products');
	});

	it('hace roundtrip con parseAccesos', () => {
		const seleccion = ['sales', 'shop', 'products'];
		expect(parseAccesos(serializeAccesos(seleccion))).toEqual(seleccion);
	});
});

describe('permiteAcceso', () => {
	it('sin restricción explícita permite cualquier módulo', () => {
		expect(permiteAcceso(undefined, 'sales')).toBe(true);
		expect(permiteAcceso('', 'cash')).toBe(true);
	});

	it('sin módulo requerido siempre permite', () => {
		expect(permiteAcceso('sales', undefined)).toBe(true);
	});

	it('respeta la lista configurada', () => {
		expect(permiteAcceso('sales,products', 'sales')).toBe(true);
		expect(permiteAcceso('sales,products', 'products')).toBe(true);
		expect(permiteAcceso('sales,products', 'shop')).toBe(false);
	});

	it('separa los módulos de ventas, comprobantes y reportes', () => {
		const accesos = 'sales,customers';
		expect(permiteAcceso(accesos, 'sales')).toBe(true);
		expect(permiteAcceso(accesos, 'customers')).toBe(true);
		expect(permiteAcceso(accesos, 'vouchers')).toBe(false);
		expect(permiteAcceso(accesos, 'reports')).toBe(false);
		expect(permiteAcceso(accesos, 'dashboard')).toBe(false);
		expect(permiteAcceso(accesos, 'templates')).toBe(false);
	});

	it('ignora formato y mayúsculas', () => {
		expect(permiteAcceso(' Sales , CASH ', 'cash')).toBe(true);
	});

	it('permite claves de extensión junto a los módulos base', () => {
		const accesos = 'sales,extension:tx-comensal';
		expect(permiteAcceso(accesos, 'sales')).toBe(true);
		expect(permiteAcceso(accesos, 'extension:tx-comensal')).toBe(true);
		expect(permiteAcceso(accesos, 'extension:tx-otra')).toBe(false);
		expect(permiteAcceso(' SALES , EXTENSION:TX-COMENSAL ', 'extension:tx-comensal')).toBe(true);
	});
});
