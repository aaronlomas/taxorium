import { describe, expect, it } from 'vitest';
import { vistaUnicaPorNombre } from './seleccion';
import type { PluginView } from './types';

function vista(id: string, nombre: string): PluginView {
	return { id, nombre, vista: (() => {}) as unknown as PluginView['vista'] };
}

describe('vistaUnicaPorNombre', () => {
	it('resuelve un nombre que identifica una sola vista', () => {
		const unica = vista('restaurant-salon', 'Comensal');

		expect(vistaUnicaPorNombre([unica], 'Comensal')).toBe(unica);
	});

	it('no resuelve un nombre repetido por dos extensiones', () => {
		const primera = vista('restaurant-salon', 'Comensal');
		const segunda = vista('comensal-salon', 'Comensal');

		expect(vistaUnicaPorNombre([primera, segunda], 'Comensal')).toBeNull();
	});

	it('no resuelve un nombre que no existe', () => {
		expect(vistaUnicaPorNombre([vista('restaurant-salon', 'Comensal')], 'Caja')).toBeNull();
	});
});
