import type { PluginView } from './types';

/**
 * Resuelve una vista por su nombre visible solo cuando ese nombre es
 * inequívoco. Varias extensiones pueden aportar vistas con el mismo nombre,
 * así que elegir la primera sería abrir la vista equivocada.
 */
export function vistaUnicaPorNombre(
	vistas: readonly PluginView[],
	nombre: string
): PluginView | null {
	const coincidencias = vistas.filter((vista) => vista.nombre === nombre);
	return coincidencias.length === 1 ? coincidencias[0] : null;
}
