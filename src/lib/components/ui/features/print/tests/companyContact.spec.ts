import { describe, expect, it } from 'vitest';
import { formatPhoneLine } from '../invoice/companyContact';

describe('formatPhoneLine', () => {
	it('junta dos teléfonos en una sola línea', () => {
		expect(formatPhoneLine('989766554', '877680965')).toBe('Telf: 989766554 - 877680965');
	});

	it('muestra un solo teléfono sin guion', () => {
		expect(formatPhoneLine('989766554')).toBe('Telf: 989766554');
		expect(formatPhoneLine(null, '877680965')).toBe('Telf: 877680965');
	});

	it('no devuelve nada cuando no hay teléfonos', () => {
		expect(formatPhoneLine()).toBe('');
		expect(formatPhoneLine('  ', null)).toBe('');
	});
});
