import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
	DEFAULT_LOGO_LAYOUT,
	getEffectiveLogoDimensions,
	getLogoLayoutStorageKey,
	getPaperKindForTemplate,
	getPresetDimensionsForTemplate,
	getPresetLogoDimensions,
	getTemplateKindForVoucher,
	getTemplateKindFromPrintable,
	readStoredLogoLayout,
	resolveLogoLayout,
	saveStoredLogoLayout
} from '../invoice/logoLayout';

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

describe('logoLayout', () => {
	it('usa una clave de almacenamiento distinta por plantilla', () => {
		const keys = ['factura', 'boleta', 'ticket'].map((template) =>
			getLogoLayoutStorageKey(template as 'factura' | 'boleta' | 'ticket')
		);

		expect(new Set(keys).size).toBe(3);
	});

	it('cambiar el tamaño de una plantilla no afecta a las demás', () => {
		saveStoredLogoLayout('factura', { position: 'left', shape: 'square', size: 'sm' });
		saveStoredLogoLayout('boleta', { size: 'lg' });

		expect(readStoredLogoLayout('factura')).toEqual({
			position: 'left',
			shape: 'square',
			size: 'sm'
		});
		expect(readStoredLogoLayout('boleta')).toEqual({ size: 'lg' });
		expect(readStoredLogoLayout('ticket')).toBeUndefined();

		expect(resolveLogoLayout('boleta')).toEqual({
			...DEFAULT_LOGO_LAYOUT,
			size: 'lg'
		});
		expect(resolveLogoLayout('ticket')).toEqual(DEFAULT_LOGO_LAYOUT);
	});

	it('el layout presente en los datos prevalece sobre el guardado', () => {
		saveStoredLogoLayout('factura', { size: 'lg' });

		expect(resolveLogoLayout('factura', { size: 'sm' })).toEqual({
			...DEFAULT_LOGO_LAYOUT,
			size: 'sm'
		});
	});

	it('guarda y resuelve dimensiones personalizadas del logo', () => {
		saveStoredLogoLayout('factura', {
			position: 'left',
			shape: 'rounded',
			size: 'md',
			width: 80,
			height: 56
		});

		expect(readStoredLogoLayout('factura')).toEqual({
			position: 'left',
			shape: 'rounded',
			size: 'md',
			width: 80,
			height: 56
		});
		expect(resolveLogoLayout('factura')).toEqual({
			...DEFAULT_LOGO_LAYOUT,
			position: 'left',
			shape: 'rounded',
			size: 'md',
			width: 80,
			height: 56
		});
	});

	it('guarda y resuelve fit, enfoque y borde del logo', () => {
		saveStoredLogoLayout('ticket', {
			position: 'banner',
			shape: 'square',
			fit: 'fill',
			alignX: 'left',
			alignY: 'top',
			bordered: false
		});

		expect(readStoredLogoLayout('ticket')).toEqual({
			position: 'banner',
			shape: 'square',
			fit: 'fill',
			alignX: 'left',
			alignY: 'top',
			bordered: false
		});
		expect(resolveLogoLayout('ticket')).toEqual({
			...DEFAULT_LOGO_LAYOUT,
			position: 'banner',
			shape: 'square',
			fit: 'fill',
			alignX: 'left',
			alignY: 'top',
			bordered: false
		});
	});

	it('ignora valores inválidos almacenados', () => {
		store.set(getLogoLayoutStorageKey('ticket'), JSON.stringify({ size: 'enorme' }));

		expect(readStoredLogoLayout('ticket')).toBeUndefined();
		expect(resolveLogoLayout('ticket')).toEqual(DEFAULT_LOGO_LAYOUT);
	});

	it('migra el layout compartido anterior únicamente al ticket', () => {
		store.set('taxorium_ticket_logo_layout', JSON.stringify({ size: 'lg' }));

		expect(readStoredLogoLayout('ticket')).toEqual({ size: 'lg' });
		expect(store.get(getLogoLayoutStorageKey('ticket'))).toBe(JSON.stringify({ size: 'lg' }));
		expect(store.has('taxorium_ticket_logo_layout')).toBe(false);
		expect(readStoredLogoLayout('factura')).toBeUndefined();
		expect(readStoredLogoLayout('boleta')).toBeUndefined();
	});

	it('expone los tamaños estándar P/M/G del ticket en la posición superior', () => {
		expect(getPresetLogoDimensions('TICKET', 'top', 'sm')).toEqual({ width: 54, height: 54 });
		expect(getPresetLogoDimensions('TICKET', 'top', 'md')).toEqual({ width: 70, height: 70 });
		expect(getPresetLogoDimensions('TICKET', 'top', 'lg')).toEqual({ width: 94, height: 94 });
	});

	it('usa el papel correcto según la plantilla', () => {
		expect(getPaperKindForTemplate('ticket')).toBe('TICKET');
		expect(getPaperKindForTemplate('factura')).toBe('A4');
		expect(getPaperKindForTemplate('boleta')).toBe('A4');

		expect(getPresetDimensionsForTemplate('ticket', 'top', 'lg')).toEqual({
			width: 94,
			height: 94
		});
		expect(getPresetDimensionsForTemplate('factura', 'top', 'md')).toEqual({
			width: 94,
			height: 94
		});
	});

	it('el tamaño personalizado prevalece sobre P/M/G y puede aplicarse por eje', () => {
		expect(getEffectiveLogoDimensions('ticket', 'top', 'lg', { width: 40, height: 30 })).toEqual({
			width: 40,
			height: 30
		});

		expect(getEffectiveLogoDimensions('ticket', 'top', 'lg', { width: 40 })).toEqual({
			width: 40,
			height: 94
		});

		expect(getEffectiveLogoDimensions('ticket', 'top', 'lg', { height: 30 })).toEqual({
			width: 94,
			height: 30
		});
	});

	it('ignora tamaños personalizados inválidos y cae al estándar P/M/G', () => {
		expect(
			getEffectiveLogoDimensions('ticket', 'top', 'md', {
				width: Number.NaN,
				height: -5
			})
		).toEqual({ width: 70, height: 70 });

		expect(getEffectiveLogoDimensions('ticket', 'top', 'md')).toEqual({ width: 70, height: 70 });
	});

	it('resuelve la plantilla según comprobante y formato de papel', () => {
		expect(getTemplateKindForVoucher('F001-00000123', 'a4')).toBe('factura');
		expect(getTemplateKindForVoucher('FC01-00000001', 'a4')).toBe('factura');
		expect(getTemplateKindForVoucher('B001-00000456', 'a4')).toBe('boleta');
		expect(getTemplateKindForVoucher('BC01-00000001', 'a4')).toBe('boleta');
		expect(getTemplateKindForVoucher('F001-00000123', 'ticket80mm')).toBe('ticket');

		expect(getTemplateKindFromPrintable({ formato: 'TICKET', serie_correlativo: 'B001-1' })).toBe(
			'ticket'
		);
		expect(getTemplateKindFromPrintable({ formato: 'A4', serie_correlativo: 'F001-1' })).toBe(
			'factura'
		);
	});
});
