import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
	getFooterDefaults,
	getFooterStorageKey,
	readStoredFooterLayout,
	resolveFooterLayout,
	saveStoredFooterLayout
} from '../invoice/footerLayout';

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

describe('footerLayout', () => {
	it('usa una clave de almacenamiento distinta por plantilla', () => {
		const keys = (['factura', 'boleta', 'ticket'] as const).map(getFooterStorageKey);
		expect(new Set(keys).size).toBe(3);
	});

	it('los valores estándar del ticket conservan el pie original', () => {
		expect(getFooterDefaults('TICKET')).toEqual({
			amountSize: 12,
			amountBold: false,
			qrPosition: 'center',
			qrSize: 128
		});
		expect(getFooterDefaults('A4').qrSize).toBe(112);
	});

	it('guarda la posición del QR por plantilla', () => {
		saveStoredFooterLayout('ticket', { qrPosition: 'left', qrSize: 160 });
		saveStoredFooterLayout('factura', { amountBold: true });

		expect(readStoredFooterLayout('ticket')).toEqual({ qrPosition: 'left', qrSize: 160 });
		expect(readStoredFooterLayout('boleta')).toBeUndefined();
		expect(resolveFooterLayout('boleta', 'A4').qrPosition).toBe('center');
	});

	it('ignora posiciones y tamaños inválidos', () => {
		store.set(
			getFooterStorageKey('ticket'),
			JSON.stringify({ qrPosition: 'arriba', qrSize: -5, amountBold: true })
		);

		expect(readStoredFooterLayout('ticket')).toEqual({ amountBold: true });
		const resolved = resolveFooterLayout('ticket', 'TICKET');
		expect(resolved.qrPosition).toBe('center');
		expect(resolved.qrSize).toBe(128);
		expect(resolved.amountBold).toBe(true);
	});

	it('el layout presente en los datos prevalece sobre el guardado', () => {
		saveStoredFooterLayout('ticket', { qrPosition: 'right' });

		expect(
			resolveFooterLayout('ticket', 'TICKET', { qrPosition: 'left', amountSize: 16 })
		).toMatchObject({ qrPosition: 'left', amountSize: 16 });
	});
});
