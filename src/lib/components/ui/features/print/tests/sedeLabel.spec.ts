import { describe, expect, it } from 'vitest';
import { resolveSedeDisplay } from '../invoice/sedeLabel';
import type { Sede } from '$lib/features/catalogos';

const sedes: Sede[] = [
	{ id: 1, codigo: '0000', label: 'Oficina Principal', activo: true },
	{ id: 2, codigo: '0001', label: 'Sucursal Norte', activo: true }
];

describe('resolveSedeDisplay', () => {
	it('usa la etiqueta del catálogo sedes', () => {
		expect(resolveSedeDisplay('0001', sedes)).toBe('0001 - Sucursal Norte');
	});

	it('muestra la oficina principal cuando no hay catálogo cargado', () => {
		expect(resolveSedeDisplay('0000', [])).toBe('0000 - Oficina Principal');
		expect(resolveSedeDisplay(undefined, [])).toBe('0000 - Oficina Principal');
	});

	it('recorta espacios y muestra solo el código de sedes desconocidas', () => {
		expect(resolveSedeDisplay('  0001  ', [])).toBe('0001');
	});
});
