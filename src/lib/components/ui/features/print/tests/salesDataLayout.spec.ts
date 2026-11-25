import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
	getSalesDataDefaults,
	getSalesDataStorageKey,
	readStoredSalesDataLayout,
	resolveSalesDataLayout,
	saveStoredSalesDataLayout
} from '../invoice/salesDataLayout';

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

describe('salesDataLayout', () => {
	it('usa una clave de almacenamiento distinta por plantilla', () => {
		const keys = (['factura', 'boleta', 'ticket'] as const).map(getSalesDataStorageKey);
		expect(new Set(keys).size).toBe(3);
	});

	it('los valores estándar dependen del papel', () => {
		expect(getSalesDataDefaults('TICKET')).toEqual({ size: 11, bold: false });
		expect(getSalesDataDefaults('A4')).toEqual({ size: 14, bold: false });
	});

	it('cambiar los datos de una plantilla no afecta a las demás', () => {
		saveStoredSalesDataLayout('ticket', { size: 13, bold: true });
		saveStoredSalesDataLayout('boleta', { size: 16 });

		expect(readStoredSalesDataLayout('ticket')).toEqual({ size: 13, bold: true });
		expect(readStoredSalesDataLayout('factura')).toBeUndefined();
		expect(resolveSalesDataLayout('factura', 'A4').size).toBe(14);
	});

	it('acepta negrita desactivada e ignora tamaños inválidos', () => {
		store.set(getSalesDataStorageKey('ticket'), JSON.stringify({ size: -5, bold: false }));

		expect(readStoredSalesDataLayout('ticket')).toEqual({ bold: false });
		const resolved = resolveSalesDataLayout('ticket', 'TICKET');
		expect(resolved.size).toBe(11);
		expect(resolved.bold).toBe(false);
	});

	it('el layout presente en los datos prevalece sobre el guardado', () => {
		saveStoredSalesDataLayout('factura', { size: 20 });

		expect(resolveSalesDataLayout('factura', 'A4', { size: 24, bold: true })).toEqual({
			size: 24,
			bold: true
		});
	});
});
