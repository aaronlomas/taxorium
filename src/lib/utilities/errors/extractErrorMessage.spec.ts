import { describe, expect, it } from 'vitest';
import { extractErrorMessage } from './extractErrorMessage';

describe('extractErrorMessage', () => {
	it('devuelve el mensaje de un Error nativo', () => {
		expect(extractErrorMessage(new Error('Fallo de red'))).toBe('Fallo de red');
	});

	it('devuelve el mensaje de un error de Supabase/PostgREST', () => {
		const error = { code: '42703', message: 'column logo_url does not exist', details: null };
		expect(extractErrorMessage(error)).toBe('column logo_url does not exist');
	});

	it('usa el texto alternativo cuando no hay mensaje', () => {
		expect(extractErrorMessage({}, 'Sin detalles')).toBe('Sin detalles');
	});
});
