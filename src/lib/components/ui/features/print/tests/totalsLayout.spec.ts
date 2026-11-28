import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
	getTotalsDefaults,
	getTotalsStorageKey,
	readStoredTotalsLayout,
	resolveTotalsLayout,
	saveStoredTotalsLayout
} from '../invoice/totalsLayout';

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

describe('totalsLayout', () => {
	it('usa una clave de almacenamiento distinta por plantilla', () => {
		const keys = (['factura', 'boleta', 'ticket'] as const).map(getTotalsStorageKey);
		expect(new Set(keys).size).toBe(3);
	});

	it('los valores estándar conservan el tamaño de cada papel', () => {
		expect(getTotalsDefaults('TICKET')).toMatchObject({
			subtotalSize: 12,
			subtotalBold: true,
			totalSize: 12,
			totalBold: true
		});
		expect(getTotalsDefaults('A4')).toMatchObject({
			subtotalSize: 14,
			subtotalBold: false,
			totalSize: 18,
			totalBold: true
		});
	});

	it('guarda y resuelve cada fila por plantilla', () => {
		saveStoredTotalsLayout('ticket', { igvSize: 9, igvBold: true });
		saveStoredTotalsLayout('factura', { totalSize: 22 });

		expect(readStoredTotalsLayout('ticket')).toEqual({ igvSize: 9, igvBold: true });
		expect(readStoredTotalsLayout('boleta')).toBeUndefined();

		const ticket = resolveTotalsLayout('ticket', 'TICKET');
		expect(ticket.igvSize).toBe(9);
		expect(ticket.igvBold).toBe(true);
		expect(ticket.subtotalSize).toBe(12);

		const factura = resolveTotalsLayout('factura', 'A4');
		expect(factura.totalSize).toBe(22);
		expect(factura.igvSize).toBe(14);
	});

	it('ignora tamaños inválidos y valores que no son booleanos', () => {
		store.set(
			getTotalsStorageKey('boleta'),
			JSON.stringify({ icbperSize: -3, icbperBold: 'si', descuentoSize: 16 })
		);

		expect(readStoredTotalsLayout('boleta')).toEqual({ descuentoSize: 16 });
		const resolved = resolveTotalsLayout('boleta', 'A4');
		expect(resolved.icbperSize).toBe(14);
		expect(resolved.icbperBold).toBe(false);
		expect(resolved.descuentoSize).toBe(16);
	});

	it('el layout presente en los datos prevalece sobre el guardado', () => {
		saveStoredTotalsLayout('factura', { gravadoSize: 20, gravadoBold: false });

		expect(
			resolveTotalsLayout('factura', 'A4', { gravadoSize: 15, gravadoBold: true })
		).toMatchObject({ gravadoSize: 15, gravadoBold: true });
	});
});
