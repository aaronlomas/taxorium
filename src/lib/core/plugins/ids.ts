/**
 * Identificadores estables para las pestañas de extensiones.
 *
 * El nombre visible de una extensión o de una vista puede repetirse (dos
 * paquetes locales pueden aportar ambos "Comensal"), por lo que la selección
 * y las pestañas se identifican por el ID del plugin, no por texto visible.
 */

const PREFIJO_DETALLE = 'plugin-detail:';
const PREFIJO_VISTA = 'plugin-view:';

export function idDetallePlugin(pluginId: string): string {
	return `${PREFIJO_DETALLE}${pluginId}`;
}

export function pluginIdDelDetalle(id: string): string | null {
	return id.startsWith(PREFIJO_DETALLE) ? id.slice(PREFIJO_DETALLE.length) : null;
}

export function idVistaPlugin(pluginId: string, vistaId: string): string {
	return `${PREFIJO_VISTA}${pluginId}:${vistaId}`;
}

export function datosVistaPlugin(id: string): { pluginId: string; vistaId: string } | null {
	if (!id.startsWith(PREFIJO_VISTA)) return null;

	const [pluginId, ...partes] = id.slice(PREFIJO_VISTA.length).split(':');
	if (!pluginId || partes.length === 0) return null;

	return { pluginId, vistaId: partes.join(':') };
}
