import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
	getVoucherFringeDefaults,
	getVoucherFringeStorageKey,
	readStoredVoucherFringeLayout,
	resolveVoucherFringeLayout,
	saveStoredVoucherFringeLayout
} from '../invoice/voucherFringeLayout';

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

describe('voucherFringeLayout', () => {
	it('usa una clave de almacenamiento distinta por plantilla', () => {
		const keys = (['factura', 'boleta', 'ticket'] as const).map(getVoucherFringeStorageKey);
		expect(new Set(keys).size).toBe(3);
	});

	it('los valores estándar dependen del papel', () => {
		expect(getVoucherFringeDefaults('TICKET')).toEqual({
			tipoSize: 12,
			tipoBold: false,
			serieSize: 16,
			serieBold: true
		});
		expect(getVoucherFringeDefaults('A4')).toEqual({
			tipoSize: 18,
			tipoBold: true,
			serieSize: 20,
			serieBold: true
		});
	});

	it('cambiar la franja de una plantilla no afecta a las demás', () => {
		saveStoredVoucherFringeLayout('ticket', { tipoSize: 14, tipoBold: true });
		saveStoredVoucherFringeLayout('factura', { serieSize: 26, serieBold: false });

		expect(readStoredVoucherFringeLayout('ticket')).toEqual({ tipoSize: 14, tipoBold: true });
		expect(readStoredVoucherFringeLayout('boleta')).toBeUndefined();
		expect(resolveVoucherFringeLayout('boleta', 'A4').serieSize).toBe(20);
	});

	it('acepta negrita desactivada e ignora tamaños inválidos', () => {
		store.set(
			getVoucherFringeStorageKey('ticket'),
			JSON.stringify({ tipoSize: -5, serieSize: 'grande', serieBold: false })
		);

		expect(readStoredVoucherFringeLayout('ticket')).toEqual({ serieBold: false });
		const resolved = resolveVoucherFringeLayout('ticket', 'TICKET');
		expect(resolved.tipoSize).toBe(12);
		expect(resolved.serieSize).toBe(16);
		expect(resolved.serieBold).toBe(false);
	});

	it('el layout presente en los datos prevalece sobre el guardado', () => {
		saveStoredVoucherFringeLayout('factura', { tipoSize: 24 });

		expect(
			resolveVoucherFringeLayout('factura', 'A4', { tipoSize: 30, tipoBold: false })
		).toMatchObject({ tipoSize: 30, tipoBold: false });
	});
});
