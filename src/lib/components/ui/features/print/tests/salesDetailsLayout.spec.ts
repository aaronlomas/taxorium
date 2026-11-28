import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
	getSalesDetailsDefaults,
	getSalesDetailsStorageKey,
	readStoredSalesDetailsLayout,
	resolveSalesDetailsLayout,
	saveStoredSalesDetailsLayout
} from '../invoice/salesDetailsLayout';

const store = new Map<string, string>();

beforeEach(() => {
	store.clear();
	vi.stubGlobal('window', {
		localStorage: {
			getItem: (key: string) => store.get(key) ?? null,
			setItem: (key: string, value: string) => void store.set(key, value),
			removeItem: (key: string) => void store.delete(key),
			clear: () => store.clear()
		}
	});
});

afterEach(() => {
	vi.unstubAllGlobals();
});

describe('salesDetailsLayout', () => {
	it('usa una clave de almacenamiento distinta por plantilla', () => {
		const keys = (['factura', 'boleta', 'ticket'] as const).map(getSalesDetailsStorageKey);
		expect(new Set(keys).size).toBe(3);
	});

	it('los valores estándar dependen del papel', () => {
		expect(getSalesDetailsDefaults('TICKET')).toEqual({
			columnsSize: 11,
			columnsBold: true,
			contentSize: 11,
			contentBold: false
		});
		expect(getSalesDetailsDefaults('A4')).toEqual({
			columnsSize: 14,
			columnsBold: true,
			contentSize: 14,
			contentBold: false
		});
	});

	it('guarda columnas y contenido de forma independiente por plantilla', () => {
		saveStoredSalesDetailsLayout('ticket', { contentSize: 9, contentBold: true });
		saveStoredSalesDetailsLayout('boleta', { columnsSize: 16 });

		expect(readStoredSalesDetailsLayout('ticket')).toEqual({
			contentSize: 9,
			contentBold: true
		});
		expect(readStoredSalesDetailsLayout('factura')).toBeUndefined();

		expect(resolveSalesDetailsLayout('ticket', 'TICKET')).toEqual({
			columnsSize: 11,
			columnsBold: true,
			contentSize: 9,
			contentBold: true
		});
		expect(resolveSalesDetailsLayout('boleta', 'A4').columnsSize).toBe(16);
	});

	it('ignora tamaños inválidos y valores que no son booleanos', () => {
		store.set(
			getSalesDetailsStorageKey('factura'),
			JSON.stringify({ columnsSize: 0, columnsBold: 1, contentSize: 13, contentBold: true })
		);

		expect(readStoredSalesDetailsLayout('factura')).toEqual({
			contentSize: 13,
			contentBold: true
		});
		const resolved = resolveSalesDetailsLayout('factura', 'A4');
		expect(resolved.columnsSize).toBe(14);
		expect(resolved.columnsBold).toBe(true);
		expect(resolved.contentSize).toBe(13);
		expect(resolved.contentBold).toBe(true);
	});

	it('el layout presente en los datos prevalece sobre el guardado', () => {
		saveStoredSalesDetailsLayout('ticket', { contentSize: 20 });

		expect(
			resolveSalesDetailsLayout('ticket', 'TICKET', { columnsSize: 12, columnsBold: false })
		).toMatchObject({ columnsSize: 12, columnsBold: false, contentSize: 11 });
	});
});
