import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
	getTextHeaderDefaults,
	getTextHeaderStorageKey,
	readStoredTextHeaderLayout,
	resolveTextHeaderLayout,
	saveStoredTextHeaderLayout
} from '../invoice/textHeaderLayout';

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

describe('textHeaderLayout', () => {
	it('usa una clave de almacenamiento distinta por plantilla', () => {
		const keys = ['factura', 'boleta', 'ticket'].map((template) =>
			getTextHeaderStorageKey(template as 'factura' | 'boleta' | 'ticket')
		);

		expect(new Set(keys).size).toBe(3);
	});

	it('los valores estándar dependen del papel y la posición del logo', () => {
		const ticketTop = getTextHeaderDefaults('TICKET', 'top');
		const a4Top = getTextHeaderDefaults('A4', 'top');

		expect(ticketTop.titleSize).toBe(14);
		expect(a4Top.titleSize).toBe(20);
		expect(ticketTop.rucSize).toBe(12);
		expect(a4Top.rucSize).toBe(18);
		expect(ticketTop.titleSpacing).toBe(0);
		expect(getTextHeaderDefaults('TICKET', 'left').titleSize).toBe(12);
	});

	it('cambiar el encabezado de una plantilla no afecta a las demás', () => {
		saveStoredTextHeaderLayout('factura', { titleSize: 28, titleSpacing: 2 });
		saveStoredTextHeaderLayout('ticket', { rucBold: false });

		expect(readStoredTextHeaderLayout('factura')).toEqual({ titleSize: 28, titleSpacing: 2 });
		expect(readStoredTextHeaderLayout('ticket')).toEqual({ rucBold: false });
		expect(readStoredTextHeaderLayout('boleta')).toBeUndefined();

		expect(resolveTextHeaderLayout('boleta', 'A4', 'top').titleSize).toBe(20);
	});

	it('acepta separación 0 y negativa (letter-spacing)', () => {
		saveStoredTextHeaderLayout('ticket', { titleSpacing: 0 });
		expect(resolveTextHeaderLayout('ticket', 'TICKET', 'top').titleSpacing).toBe(0);

		saveStoredTextHeaderLayout('ticket', { titleSpacing: -1.5 });
		expect(readStoredTextHeaderLayout('ticket')).toEqual({ titleSpacing: -1.5 });
		expect(resolveTextHeaderLayout('ticket', 'TICKET', 'top').titleSpacing).toBe(-1.5);
	});

	it('ignora tamaños inválidos almacenados', () => {
		store.set(
			getTextHeaderStorageKey('ticket'),
			JSON.stringify({ titleSize: -5, addressSize: 'grande', rucBold: true })
		);

		expect(readStoredTextHeaderLayout('ticket')).toEqual({ rucBold: true });
		const resolved = resolveTextHeaderLayout('ticket', 'TICKET', 'top');
		expect(resolved.titleSize).toBe(14);
		expect(resolved.rucBold).toBe(true);
	});

	it('el layout presente en los datos prevalece sobre el guardado', () => {
		saveStoredTextHeaderLayout('factura', { titleSize: 28 });

		expect(
			resolveTextHeaderLayout('factura', 'A4', 'top', { titleSize: 32, titleSpacing: 3 })
		).toMatchObject({ titleSize: 32, titleSpacing: 3 });
	});

	it('resuelve todos los valores desde el estándar cuando no hay configuración', () => {
		expect(resolveTextHeaderLayout('ticket', 'TICKET', 'top')).toEqual({
			titleSize: 14,
			titleSpacing: 0,
			addressSize: 12,
			addressBold: false,
			rucSize: 12,
			rucBold: true,
			phoneSize: 12,
			phoneBold: false
		});
	});
});
